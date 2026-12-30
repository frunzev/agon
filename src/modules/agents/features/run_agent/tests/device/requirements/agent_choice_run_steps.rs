use agon_shared::policies::DEFAULT_PROTECTED_PATTERNS;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::device::requirements::agent_choice_world::AgentChoiceWorld;
use crate::support::requirements::agent_choice_names::{
    AgentProgram, find_agent_program, identify_effort, identify_model,
};
use crate::support::requirements::agent_starts::AgentStart;
use crate::support::requirements::runners_steps::captured;

const MODEL_OPTION: &str = "--model";
const CHOICE_WORDS: [&str; 4] =
    ["--model", "--effort", "model=", "model_reasoning_effort"];

fn find_captured_agent(
    captures: &StepCaptures,
) -> Result<&'static AgentProgram, String> {
    find_agent_program(&captured(captures, 0)?)
}

fn describe_plain_doer(captures: &StepCaptures) -> Result<Value, String> {
    let agent = find_captured_agent(captures)?;
    Ok(json!({ "kind": "one_agent", "agent": agent.kind }))
}

fn check_default_hiding(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let views = fleet.run(&json!({ "command": "list_workspaces" }))?;
    let hidden = &views[0]["workspace"]["protected_files"]["patterns"];
    if hidden != &json!(DEFAULT_PROTECTED_PATTERNS.as_slice()) {
        return Err(format!("the workspace hides {hidden}"));
    }
    Ok(())
}

fn plan_chosen_task(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut doer = describe_plain_doer(captures)?;
    doer["model"] = json!(identify_model(&captured(captures, 1)?)?);
    doer["effort"] = json!(identify_effort(&captured(captures, 2)?)?);
    world.doer = Some(doer);
    Ok(())
}

fn plan_plain_task(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.doer = Some(describe_plain_doer(captures)?);
    Ok(())
}

fn start_on_a_runner(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_planned_task()
}

fn wait_for_program(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
) -> Result<AgentStart, String> {
    let agent = find_captured_agent(captures)?;
    let start = world.wait_for_agent_start()?;
    if start.program != agent.program {
        return Err(format!("the program {} was started", start.program));
    }
    Ok(start)
}

fn require_option(
    start: &AgentStart,
    option: &str,
    value: &str,
) -> Result<(), String> {
    let wanted = [option.to_owned(), value.to_owned()];
    let is_given = start.arguments.windows(2).any(|pair| pair == wanted);
    if !is_given {
        let arguments = &start.arguments;
        return Err(format!("{wanted:?} is missing in {arguments:?}"));
    }
    Ok(())
}

fn check_model(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = wait_for_program(world, captures)?;
    let model = identify_model(&captured(captures, 1)?)?;
    require_option(&start, MODEL_OPTION, model)
}

fn check_effort(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = wait_for_program(world, captures)?;
    let agent = find_captured_agent(captures)?;
    let effort = identify_effort(&captured(captures, 1)?)?;
    let (option, value) = agent.describe_effort(effort);
    require_option(&start, option, &value)
}

fn check_no_choice(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = wait_for_program(world, captures)?;
    for argument in &start.arguments {
        if CHOICE_WORDS.iter().any(|word| argument.starts_with(word)) {
            return Err(format!("the agent was started with {argument}"));
        }
    }
    Ok(())
}

pub const CHOSEN_RUN_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "the workspace hides the default files",
        handler: check_default_hiding,
    },
    StepDefinition {
        pattern: "a task for {string} with the model {string} and effort \
                  {string}",
        handler: plan_chosen_task,
    },
    StepDefinition {
        pattern: "a task for {string} without a model or an effort",
        handler: plan_plain_task,
    },
    StepDefinition {
        pattern: "a task for {string}",
        handler: plan_plain_task,
    },
    StepDefinition {
        pattern: "a runner starts the task",
        handler: start_on_a_runner,
    },
    StepDefinition {
        pattern: "{string} is started with the model {string}",
        handler: check_model,
    },
    StepDefinition {
        pattern: "{string} is started with the effort {string}",
        handler: check_effort,
    },
    StepDefinition {
        pattern: "{string} is started without naming a model or an effort",
        handler: check_no_choice,
    },
];
