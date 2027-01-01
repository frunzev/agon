use std::sync::Arc;

use agon_modules::tasks::RunOutcome;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use tokio::runtime::Runtime;

use crate::support::error_description::describe;
use crate::support::requirements::bound_features::{
    RULES_FEATURE, RUNNER_TAG, load_bound_rules,
};
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::runners_steps::captured;
use crate::support::runner::assignments::{follow_up_with, rule_titled};
use crate::support::runner::executor_support::execute_and_read_events;
use crate::support::runner::fake_agent::read_prompt;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::leftover_changes::{
    AGENTS_FILE_NAME, PROJECT_AGENTS_NOTES, committed_agents_file,
};
use crate::support::runner::shared_tasks::SharedTask;
use crate::support::runner::support::TestResult;

const PROJECT_FILES: [(&str, &str); 1] =
    [(AGENTS_FILE_NAME, PROJECT_AGENTS_NOTES)];
const RUNNER_NUMBER: usize = 1;
const QUIET_TASK: &str = "look-around";
const NOTING_TASK: &str = "note-it\nplease-note-for-agents";
const NEW_NOTES: &str = "Written by note-it";
const KEPT_SESSION: &str = "session-look-around";
const NEXT_MESSAGE: &str = "go-on";
const RULE_LIST: &str = "# Rules";
const NO_RULES_NOW: &str = "No rules are set here now.";

#[derive(Default)]
struct RulesWorld {
    rules: Vec<(String, bool)>,
    task: Option<SharedTask>,
    prompt: String,
}

impl RulesWorld {
    fn work_on(
        &mut self,
        mut task: SharedTask,
        server: FakeServer,
        prompt_name: &str,
    ) -> TestResult<()> {
        task.assignment.rules.clear();
        for (number, (title, is_on)) in (0x300..).zip(&self.rules) {
            task.assignment
                .rules
                .push(rule_titled(number, title, *is_on));
        }
        let configuration = task.configure_runner(RUNNER_NUMBER)?;
        let server = Arc::new(server);
        let assignment = task.assignment.clone();
        let working =
            execute_and_read_events(&server, &configuration, assignment);
        let (outcome, events) = Runtime::new()?.block_on(working)?;
        if outcome != RunOutcome::Finished {
            return Err(format!("the task did not finish: {events:?}").into());
        }
        self.prompt = read_prompt(&task.folders, prompt_name)?;
        self.task = Some(task);
        Ok(())
    }

    fn read_work(&self) -> Result<String, String> {
        let task = self.task.as_ref().ok_or("no agent worked yet")?;
        let here = task.prepare_on(RUNNER_NUMBER).map_err(describe)?;
        let committed =
            committed_agents_file(&here.worktree.folder).map_err(describe)?;
        committed.ok_or_else(|| "the work holds no AGENTS.md".to_owned())
    }
}

fn start_work(
    world: &mut RulesWorld,
    title: &str,
    prompt_name: &str,
) -> Result<(), String> {
    let task = SharedTask::titled(title, &PROJECT_FILES).map_err(describe)?;
    let server = FakeServer::with_queue(Vec::new());
    world.work_on(task, server, prompt_name).map_err(describe)
}

fn keep_project_notes(
    _world: &mut RulesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(&captured(captures, 0)?, AGENTS_FILE_NAME)
}

fn turn_rule_on(
    world: &mut RulesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.rules.push((captured(captures, 0)?, true));
    Ok(())
}

fn turn_rule_off(
    world: &mut RulesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.rules.push((captured(captures, 0)?, false));
    Ok(())
}

fn work_on_task(
    world: &mut RulesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    start_work(world, QUIET_TASK, QUIET_TASK)
}

fn write_new_notes(
    world: &mut RulesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    start_work(world, NOTING_TASK, "note-it")
}

fn tell_rule_in_task(
    world: &mut RulesWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    turn_rule_on(world, captures, table)?;
    start_work(world, QUIET_TASK, QUIET_TASK)?;
    check_told(world, captures, table)
}

fn go_on_without_rule(
    world: &mut RulesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.rules = vec![(captured(captures, 0)?, false)];
    let mut task = world.task.take().ok_or("no agent worked yet")?;
    task.assignment.run.agent_session = Some(KEPT_SESSION.to_owned());
    task.assignment.follow_up = follow_up_with(Some(0));
    let server =
        FakeServer::with_queue(Vec::new()).with_user_messages(&[NEXT_MESSAGE]);
    world.work_on(task, server, NEXT_MESSAGE).map_err(describe)
}

fn check_told(
    world: &mut RulesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let is_told = world.prompt.contains(&title);
    is_told.then_some(()).ok_or_else(|| world.prompt.clone())
}

fn check_not_told(
    world: &mut RulesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let is_told = world.prompt.contains(&title);
    (!is_told).then_some(()).ok_or_else(|| world.prompt.clone())
}

fn check_hears_no_rules(
    world: &mut RulesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let hears_it = world.prompt.contains(NO_RULES_NOW);
    hears_it.then_some(()).ok_or_else(|| world.prompt.clone())
}

fn check_notes_kept(
    world: &mut RulesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let notes = world.read_work()?;
    (notes == PROJECT_AGENTS_NOTES).then_some(()).ok_or(notes)
}

fn check_new_notes(
    world: &mut RulesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let notes = world.read_work()?;
    (notes == NEW_NOTES).then_some(()).ok_or(notes)
}

fn check_no_rules_in_work(
    world: &mut RulesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let notes = world.read_work()?;
    (!notes.contains(RULE_LIST)).then_some(()).ok_or(notes)
}

const TOLD_RULES_STEPS: &[StepDefinition<RulesWorld>] = &[
    StepDefinition {
        pattern: "the project has its own {word}",
        handler: keep_project_notes,
    },
    StepDefinition {
        pattern: "the rule {string} is on",
        handler: turn_rule_on,
    },
    StepDefinition {
        pattern: "the rule {string} is off",
        handler: turn_rule_off,
    },
    StepDefinition {
        pattern: "an agent works on a task of the project",
        handler: work_on_task,
    },
    StepDefinition {
        pattern: "an agent of a task writes a new AGENTS.md",
        handler: write_new_notes,
    },
    StepDefinition {
        pattern: "an agent was told the rule {string} in a task",
        handler: tell_rule_in_task,
    },
    StepDefinition {
        pattern: "the user turns {string} off and writes to the agent",
        handler: go_on_without_rule,
    },
    StepDefinition {
        pattern: "the agent is told {string}",
        handler: check_told,
    },
    StepDefinition {
        pattern: "the agent is not told {string}",
        handler: check_not_told,
    },
    StepDefinition {
        pattern: "the agent hears that no rules are set now",
        handler: check_hears_no_rules,
    },
    StepDefinition {
        pattern: "the AGENTS.md of the project is as it was",
        handler: check_notes_kept,
    },
    StepDefinition {
        pattern: "the work of the task holds the new AGENTS.md",
        handler: check_new_notes,
    },
    StepDefinition {
        pattern: "no rule of Agon stands in the work of the task",
        handler: check_no_rules_in_work,
    },
];

#[test]
fn rules_runner_scenarios_pass() -> Result<(), String> {
    let feature = load_bound_rules(RULES_FEATURE)?;
    run_tagged_scenarios(
        &feature,
        RUNNER_TAG,
        TOLD_RULES_STEPS,
        RulesWorld::default,
    )
    .map_err(describe)
}
