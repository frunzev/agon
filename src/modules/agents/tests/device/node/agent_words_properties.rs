use agon_modules::agents::ImproveSkillRequest;
use agon_modules::tasks::RunnerServer;
use agon_shared::ids::SkillId;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::command_builders::{
    create_skill_command, prepare_workspace,
};
use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::runner_access::{
    ClaimedRun, claim_started_task, started_task_command,
};

const WORD_CASES: u32 = 12;
const SKILL_NAME: &str = "release-notes";
const FIRST_WORDS: &str = "the first words";
const SUMMARY: &str = "1 line changed";
const AUTO: &str = "auto";
const ASK_ME: &str = "ask_me";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Author {
    Person,
    Agent,
}

#[derive(Clone, Copy, Debug)]
enum SkillAction {
    AgentImproves,
    PersonRewrites,
    PersonRenames,
    PersonUndoes,
    PersonAddsWorkspace,
}

#[derive(Debug)]
struct WordsDesk {
    claimed: ClaimedRun,
    skill_id: SkillId,
    written: usize,
}

impl WordsDesk {
    fn open(improvement: &str) -> Result<Self, String> {
        let prepared = prepare_workspace()?;
        let mut skill =
            create_skill_command(&prepared.workspace_id, FIRST_WORDS);
        skill["improvement"] = json!(improvement);
        let skill = prepared.device.run(&skill)?;
        let skill_id = read_text(&skill, "/id")?;
        let skill_id = SkillId(Uuid::parse_str(&skill_id).map_err(describe)?);
        let task = started_task_command(&prepared, "made-up details");
        let claimed = claim_started_task(prepared, &task)?;
        Ok(Self {
            claimed,
            skill_id,
            written: 0,
        })
    }

    fn run(&self, command: &Value) -> Result<Value, String> {
        self.claimed.prepared.device.run(command)
    }

    fn write_words(&mut self) -> String {
        self.written += 1;
        format!("other-words-{}", self.written)
    }

    fn propose(&self, words: &str) -> Result<(), String> {
        let request = ImproveSkillRequest {
            run_id: self.claimed.assignment.run.id,
            summary: SUMMARY.to_owned(),
            instructions: words.to_owned(),
            proof: None,
        };
        let runner = &self.claimed.runner;
        let proposing =
            runner.propose_skill_improvement(self.skill_id, &request);
        self.claimed.runtime.block_on(proposing).map_err(describe)
    }

    fn show_skill(&self) -> Result<Value, String> {
        let skills = self.run(&json!({
            "command": "list_skills",
            "workspace_id": self.claimed.prepared.workspace_id,
        }))?;
        Ok(skills[0].clone())
    }

    fn save(&self, changes: &[(&str, &str)]) -> Result<(), String> {
        let shown = self.show_skill()?;
        let mut update = json!({
            "command": "update_skill",
            "workspace_id": self.claimed.prepared.workspace_id,
            "skill_id": self.skill_id,
        });
        for field in [
            "name",
            "summary",
            "instructions",
            "scope",
            "usage",
            "improvement",
        ] {
            update[field] = shown[field].clone();
        }
        for (field, value) in changes {
            update[*field] = json!(value);
        }
        self.run(&update).map(|_saved| ())
    }

    fn act(&mut self, action: SkillAction) -> Result<(), String> {
        let words = self.write_words();
        match action {
            SkillAction::AgentImproves => self.propose(&words),
            SkillAction::PersonRewrites => {
                self.save(&[("instructions", &words)])
            }
            SkillAction::PersonRenames => self.save(&[("summary", &words)]),
            SkillAction::PersonUndoes => {
                let undoing = self.run(&json!({
                    "command": "undo_skill_change",
                    "skill_id": self.skill_id,
                }));
                undoing.map(|_restored| ())
            }
            SkillAction::PersonAddsWorkspace => {
                let adding = self.run(&json!({
                    "command": "create_workspace",
                    "name": words,
                }));
                adding.map(|_added| ())
            }
        }
    }

    fn waits_for_person(&self) -> Result<bool, String> {
        let waiting = self.run(&json!({ "command": "list_unconfirmed" }))?;
        let waiting = waiting.as_array().ok_or("the list is no list")?;
        Ok(waiting.iter().any(|item| item["name"] == SKILL_NAME))
    }

    fn save_proposal_as_server(&self) -> Result<(), String> {
        let server = &self.claimed.prepared.server;
        let requests = server.recorded_requests();
        let sent = requests
            .iter()
            .rfind(|request| request.path.ends_with("/improvements"))
            .ok_or("no improvement was sent")?;
        let sent: Value =
            serde_json::from_slice(&sent.body).map_err(describe)?;
        let skill_id = self.skill_id.0.to_string();
        server.rewrite_stored_state(|state| {
            let stored = &mut state["skills"][skill_id];
            stored["instructions"] = sent["instructions"].clone();
            stored["instructions_proof"] = sent["proof"].clone();
        })
    }
}

fn any_action() -> impl Strategy<Value = SkillAction> {
    prop_oneof![
        3 => Just(SkillAction::AgentImproves),
        1 => Just(SkillAction::PersonRewrites),
        1 => Just(SkillAction::PersonRenames),
        2 => Just(SkillAction::PersonUndoes),
        1 => Just(SkillAction::PersonAddsWorkspace),
    ]
}

fn has_person_rewritten(versions: &[Author]) -> bool {
    versions
        .iter()
        .skip(1)
        .any(|author| *author == Author::Person)
}

fn follow(versions: &mut Vec<Author>, action: SkillAction) -> bool {
    match action {
        SkillAction::AgentImproves if has_person_rewritten(versions) => {}
        SkillAction::AgentImproves => versions.push(Author::Agent),
        SkillAction::PersonRewrites => versions.push(Author::Person),
        SkillAction::PersonRenames | SkillAction::PersonAddsWorkspace => {}
        SkillAction::PersonUndoes => {
            if versions.last() != Some(&Author::Agent) {
                return false;
            }
            versions.pop();
        }
    }
    true
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORD_CASES))]

    #[test]
    fn test_ask_me_property_words_of_an_agent_always_wait_for_the_person(
        actions in vec(any_action(), 1..7),
    ) {
        let mut desk = WordsDesk::open(AUTO).map_err(fail)?;
        let mut versions = vec![Author::Person];
        let mut is_shared = false;
        for action in actions {
            let is_possible = follow(&mut versions, action);
            let acted = desk.act(action);
            prop_assert_eq!(acted.is_ok(), is_possible, "{:?}", acted);
            is_shared |=
                matches!(action, SkillAction::PersonAddsWorkspace);
            if is_shared && matches!(action, SkillAction::PersonUndoes) {
                return Ok(());
            }
            prop_assert!(!desk.waits_for_person().map_err(fail)?);
        }

        desk.save(&[("improvement", ASK_ME)]).map_err(fail)?;

        let is_of_agent = versions.last() == Some(&Author::Agent);
        prop_assert_eq!(desk.waits_for_person().map_err(fail)?, is_of_agent);
    }

    #[test]
    fn test_improve_skill_property_a_server_cannot_approve_for_the_person(
        words in "[a-z]{4,16}",
        may_improve in any::<bool>(),
    ) {
        let improvement = if may_improve { AUTO } else { ASK_ME };
        let desk = WordsDesk::open(improvement).map_err(fail)?;
        desk.propose(&words).map_err(fail)?;

        desk.save_proposal_as_server().map_err(fail)?;

        let shown = desk.show_skill().map_err(fail)?;
        prop_assert_eq!(&shown["instructions"], &json!(words));
        let waits = desk.waits_for_person().map_err(fail)?;
        prop_assert_eq!(waits, !may_improve);
    }
}
