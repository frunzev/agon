use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::choose_agent::device::requirements::agent_subscription_names::read_name;
use crate::connect_agent::device::requirements::agent_subscription_steps::{
    check_logins_again, wait_for_logged_in,
};
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, OWN_RUNNER_NAME,
};
use crate::support::requirements::agent_programs::{
    break_logout, is_agent_logged_in,
};
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, show_run};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const SECONDS_PER_MINUTE: u64 = 60;
const MAY_STAY_VALID: &str = "may_stay_valid";

fn check_not_added(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removed = read_name(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    check_logins_again(fleet)?;
    wait_for_logged_in(fleet, removed.program.kind, &[])
}

fn check_task_refused(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_name = captured(captures, 0)?;
    let run_id = world.run_id.clone().ok_or("no task was started")?;
    let fleet = world.fleet()?;
    let reason = wait_for(CLAIM_LIMIT, "the task to fail", || {
        let run = show_run(fleet, &run_id)?;
        Ok(run["failure"]["reason"].as_str().map(str::to_owned))
    })?;
    let expected = format!("{agent_name} is not logged in on this runner");
    if reason.contains(&expected) {
        return Ok(());
    }
    Err(format!("the task failed with {reason:?}"))
}

fn check_own_login_stays(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removed = read_name(&captured(captures, 0)?)?;
    let runner = world.fleet()?.runner(OWN_RUNNER_NAME)?;
    if is_agent_logged_in(runner.home.path(), removed.program.program) {
        return Ok(());
    }
    Err(format!("{} was logged out", removed.program.label))
}

fn stop_logging_out(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let broken = read_name(&captured(captures, 0)?)?;
    let runner = world.fleet()?.runner(OWN_RUNNER_NAME)?;
    break_logout(runner.home.path(), broken.program.program)
}

fn check_told_about_login(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_name = captured(captures, 0)?;
    if world.left_login == MAY_STAY_VALID {
        return Ok(());
    }
    Err(format!("the login of {agent_name}: {}", world.left_login))
}

fn report_rarely(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let seconds = captures.numbers[0] * SECONDS_PER_MINUTE;
    world.fleet()?.claim_seconds = seconds;
    Ok(())
}

pub const REMOVAL_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "this computer looks for work only every {int} minutes",
        handler: report_rarely,
    },
    StepDefinition {
        pattern: "{string} cannot log out any more",
        handler: stop_logging_out,
    },
    StepDefinition {
        pattern: "the user is told that the login of {string} may stay valid",
        handler: check_told_about_login,
    },
    StepDefinition {
        pattern: "{string} is not added on this computer any more",
        handler: check_not_added,
    },
    StepDefinition {
        pattern: "the task fails because {string} is not logged in there",
        handler: check_task_refused,
    },
    StepDefinition {
        pattern: "the user is still logged in to {string} outside Agon",
        handler: check_own_login_stays,
    },
];
