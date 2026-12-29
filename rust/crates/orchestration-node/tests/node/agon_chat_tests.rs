use orchestration_core::agent_choice::{
    AgentChoice, AgentEffort, read_step_choice,
};
use orchestration_core::agent_subscription::ExtraSubscriptionNumber;
use orchestration_core::workflow::{AgentKind, WorkflowAgent};
use orchestration_node::commands::command_names;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::agon_desk::{AgonDesk, open_desk_or_panic};
use crate::support::command_builders::PreparedWorkspace;
use crate::support::entity_strategies::sample_workflow;
use crate::support::test_device::{fail, read_text};

const FIRST_MESSAGE: &str = "fix the login bug in api";
const FIRST_MESSAGE_CASES: u32 = 2;
const MOST_MORE_WORKSPACES: usize = 2;
const MOST_CHATS: usize = 4;
const COMMANDS_ONLY_THE_APP_KNOWS: [&str; 5] = [
    "delete_job",
    "open_section",
    "open_workspace",
    "search_tasks",
    "group_tasks_by_project",
];
const COMMAND_LINE_PREFIX: &str = "- ";
const CHOICE_FORM_OPENING: &str = "CHOICE FIELDS: ";
const STEP_FORM_OPENING: &str = "STEP: ";
const OWN_AGENT_OPENING: &str = "The user chose ";
const HIGHEST_SUBSCRIPTION: u32 = 1000;
const FORBIDDEN_COMMANDS: [&str; 7] = [
    "approve_pairing",
    "revoke_device",
    "sign_workflow",
    "set_protected_files",
    "add_device_to_workspace",
    "save_agent_api_key",
    "answer_person_step",
];

fn start_command(prepared: &PreparedWorkspace, message: &str) -> Value {
    json!({
        "command": "start_agon_chat",
        "workspace_id": prepared.workspace_id,
        "message": message,
    })
}

fn create_workspaces(
    desk: &AgonDesk,
    count: usize,
) -> Result<Vec<Value>, String> {
    let mut workspace_ids = vec![json!(desk.prepared.workspace_id)];
    for number in 0..count {
        let created = desk.prepared.device.run(&json!({
            "command": "create_workspace",
            "name": format!("workspace-{number}"),
        }))?;
        workspace_ids.push(created["id"].clone());
    }
    Ok(workspace_ids)
}

fn start_chat_or_panic(desk: &AgonDesk, message: &str) -> Value {
    let command = start_command(&desk.prepared, message);
    match desk.prepared.device.run(&command) {
        Ok(chat) => chat,
        Err(problem) => panic!("the chat with Agon starts: {problem}"),
    }
}

fn read_agon_instructions(desk: &AgonDesk) -> String {
    match desk.claim_chat() {
        Ok(assignment) => assignment.task.details,
        Err(problem) => panic!("a runner claims the chat: {problem}"),
    }
}

fn chosen_step_strategy() -> impl Strategy<Value = WorkflowAgent> {
    let choice = (2..=HIGHEST_SUBSCRIPTION, "[a-z]{1,8}");
    choice.prop_filter_map("a step of a subscription", |(number, model)| {
        let step =
            sample_workflow(&[FIRST_MESSAGE.to_owned()]).agents.pop()?;
        Some(WorkflowAgent {
            subscription: ExtraSubscriptionNumber::try_from(number).ok(),
            model: Some(model),
            effort: Some(AgentEffort::High),
            ..step
        })
    })
}

fn find_form<'text>(instructions: &'text str, opening: &str) -> &'text str {
    let mut lines = instructions.lines();
    let form = lines.find(|line| line.starts_with(opening));
    form.unwrap_or_default()
}

#[test]
fn a_workspace_without_a_chat_finds_none() {
    let desk = open_desk_or_panic();

    assert_eq!(desk.find_chat(), Ok(Value::Null));
}

#[test]
fn a_started_chat_is_found_with_its_first_message() {
    let desk = open_desk_or_panic();

    let started = start_chat_or_panic(&desk, FIRST_MESSAGE);

    assert_eq!(started["first_message"], FIRST_MESSAGE);
    assert_eq!(desk.find_chat(), Ok(started));
}

#[test]
fn a_newer_chat_replaces_the_earlier_one() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);

    let newer = start_chat_or_panic(&desk, "make a skill");

    assert_eq!(desk.find_chat(), Ok(newer));
}

#[test]
fn an_empty_first_message_is_refused() {
    let desk = open_desk_or_panic();

    let refused = desk
        .prepared
        .device
        .run(&start_command(&desk.prepared, " \n"));

    assert_eq!(refused, Err("the message cannot be empty".to_owned()));
}

#[test]
fn the_chat_with_agon_is_not_listed_as_a_task() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);

    let listed = desk.prepared.device.run(&json!({
        "command": "list_tasks",
        "workspace_id": desk.prepared.workspace_id,
    }));

    let Ok(listed) = listed else {
        panic!("the tasks are listed: {listed:?}");
    };
    assert_eq!(listed["tasks"], json!([]));
}

#[test]
fn agon_is_told_only_commands_the_app_knows() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);

    let instructions = read_agon_instructions(&desk);

    let mut known_names = command_names();
    known_names.extend(COMMANDS_ONLY_THE_APP_KNOWS);
    let mut told_names = Vec::new();
    for line in instructions.lines() {
        let Some(command_line) = line.strip_prefix(COMMAND_LINE_PREFIX) else {
            continue;
        };
        let name = command_line.split(' ').next().unwrap_or_default();
        assert!(known_names.contains(&name), "unknown command {name}");
        told_names.push(name.to_owned());
    }
    assert!(told_names.contains(&"create_task".to_owned()));
    assert!(told_names.contains(&"open_workspace".to_owned()));
    for forbidden in FORBIDDEN_COMMANDS {
        assert!(!told_names.contains(&forbidden.to_owned()), "{forbidden}");
    }
}

#[test]
fn test_start_agon_chat_property_any_first_message_is_kept() {
    let desk = open_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(FIRST_MESSAGE_CASES));

    let outcome = runner.run(&"\\PC{0,80}[a-z]\\PC{0,80}", |message| {
        let command = start_command(&desk.prepared, &message);
        let started = desk.prepared.device.run(&command).map_err(fail)?;
        let found = desk.find_chat().map_err(fail)?;

        let kept = read_text(&found, "/first_message").map_err(fail)?;
        prop_assert_eq!(kept, message);
        prop_assert_eq!(&found["run_id"], &started["run_id"]);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_start_agon_chat_property_agon_is_told_every_field_of_a_choice() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);
    let instructions = read_agon_instructions(&desk);
    let choice_form = find_form(&instructions, CHOICE_FORM_OPENING);
    let step_form = find_form(&instructions, STEP_FORM_OPENING);

    let outcome = TestRunner::default().run(&chosen_step_strategy(), |step| {
        let choice = json!(read_step_choice(&step));
        for (form, sent) in [(choice_form, choice), (step_form, json!(step))] {
            let fields = sent.as_object().cloned().unwrap_or_default();
            prop_assert!(!fields.is_empty());
            for field in fields.keys() {
                let is_told = form.contains(&format!("\"{field}\""));
                prop_assert!(is_told, "{field} is not in {form}");
            }
        }
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_start_agon_chat_property_agon_gives_its_own_agent_to_tasks() {
    let mut runner = TestRunner::new(Config::with_cases(FIRST_MESSAGE_CASES));
    let agents = select(vec![AgentKind::ClaudeCode, AgentKind::Codex]);

    let outcome = runner.run(&agents, |agent| {
        let desk = open_desk_or_panic();
        let mut command = start_command(&desk.prepared, FIRST_MESSAGE);
        command["choice"] = json!(AgentChoice::plain(agent));
        desk.prepared.device.run(&command).map_err(fail)?;

        let instructions = read_agon_instructions(&desk);

        let told = find_form(&instructions, OWN_AGENT_OPENING);
        let own_fields = json!({ "agent": agent }).to_string();
        prop_assert!(told.contains(&own_fields), "{}", told);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_find_agon_chat_property_the_newest_of_every_workspace_is_found() {
    let desk = open_desk_or_panic();
    let workspace_ids = match create_workspaces(&desk, MOST_MORE_WORKSPACES) {
        Ok(workspace_ids) => workspace_ids,
        Err(problem) => panic!("the workspaces are created: {problem}"),
    };
    let mut runner = TestRunner::new(Config::with_cases(FIRST_MESSAGE_CASES));
    let choices = vec(0..workspace_ids.len(), 1..=MOST_CHATS);

    let outcome = runner.run(&choices, |chosen_positions| {
        let mut newest_chat = Value::Null;
        for position in chosen_positions {
            let workspace_id = &workspace_ids[position];
            newest_chat = desk
                .prepared
                .device
                .run(&json!({
                    "command": "start_agon_chat",
                    "workspace_id": workspace_id,
                    "message": FIRST_MESSAGE,
                }))
                .map_err(fail)?;
            prop_assert_eq!(&newest_chat["workspace_id"], workspace_id);
        }

        prop_assert_eq!(desk.find_chat(), Ok(newest_chat));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
