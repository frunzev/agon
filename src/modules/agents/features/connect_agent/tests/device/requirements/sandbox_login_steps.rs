use std::fs;
use std::os::unix::fs::PermissionsExt;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::choose_agent::device::requirements::agent_subscription_names::{
    NamedSubscription, read_name,
};
use crate::connect_agent::device::requirements::agent_subscription_steps::{
    check_logins_again, finish_login,
};
use crate::device::requirements::agent_choice_world::{
    AgentChoiceWorld, CONTAINER_PLACE, OWN_RUNNER_NAME,
};
use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::log_agent_in;
use crate::support::requirements::fleet_work::write_request_file;
use crate::support::requirements::runner_process::StartingPlace;
use crate::support::requirements::runners_steps::captured;

const ENTERED_ACCOUNT_FILE_NAME: &str = "entered-account";
const OLDER_CREDENTIAL_FILE_NAME: &str = "agent-credential.key";
pub const TOKEN_START: &str = "sk-ant-oat01-";
const OWNER_ONLY: u32 = 0o600;

fn start_container_login(
    world: &mut AgentChoiceWorld,
    named: &NamedSubscription,
) -> Result<(), String> {
    let mut start = named.describe();
    start["command"] = json!("start_agent_login");
    start["place"] = json!(CONTAINER_PLACE);
    world.fleet()?.run_on_machine(OWN_RUNNER_NAME, &start)?;
    Ok(())
}

pub fn log_in_to_sandbox(
    world: &mut AgentChoiceWorld,
    named: &NamedSubscription,
) -> Result<(), String> {
    start_container_login(world, named)?;
    let fleet = world.fleet()?;
    write_request_file(
        fleet.records_folder(),
        ENTERED_ACCOUNT_FILE_NAME,
        &named.account(),
    )?;
    let typed_code = json!({
        "command": "type_agent_login",
        "keys": format!("{}\r", named.account()),
    });
    fleet.run_on_machine(OWN_RUNNER_NAME, &typed_code)?;
    finish_login(fleet)?;
    let entered = fleet.records_folder().join(ENTERED_ACCOUNT_FILE_NAME);
    if entered.exists() {
        fs::remove_file(entered).map_err(describe)?;
    }
    Ok(())
}

fn log_in_as_named(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    log_in_to_sandbox(world, &read_name(&captured(captures, 0)?)?)
}

fn log_one_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.pair_with_sandbox(OWN_RUNNER_NAME, StartingPlace::Container)?;
    log_in_to_sandbox(world, &read_name(&captured(captures, 0)?)?)
}

fn log_both_in(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.pair_with_sandbox(OWN_RUNNER_NAME, StartingPlace::Container)?;
    log_in_to_sandbox(world, &read_name(&captured(captures, 0)?)?)?;
    log_in_to_sandbox(world, &read_name(&captured(captures, 1)?)?)
}

fn log_in_on_computer(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.pair_with_sandbox(OWN_RUNNER_NAME, StartingPlace::Container)?;
    let home = world.fleet()?.runner(OWN_RUNNER_NAME)?.home.path();
    for index in 0..2 {
        let named = read_name(&captured(captures, index)?)?;
        log_agent_in(home, named.program.program)?;
    }
    Ok(())
}

fn look_for_logins(
    world: &mut AgentChoiceWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_logins_again(world.fleet()?).map(|_status| ())
}

fn keep_login_in_older_app(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let account = read_name(&captured(captures, 0)?)?.account();
    world.pair_with_sandbox(OWN_RUNNER_NAME, StartingPlace::Container)?;
    let fleet = world.fleet()?;
    fleet.runner_mut(OWN_RUNNER_NAME)?.kill();
    let credential = json!({
        "kind": "long_lived_token",
        "secret": format!("{TOKEN_START}{account}"),
    });
    let file = fleet
        .runner_data_folder(OWN_RUNNER_NAME)?
        .join(OLDER_CREDENTIAL_FILE_NAME);
    fs::write(&file, credential.to_string()).map_err(describe)?;
    let owner_only = fs::Permissions::from_mode(OWNER_ONLY);
    fs::set_permissions(file, owner_only).map_err(describe)?;
    fleet.restart_machine(OWN_RUNNER_NAME)
}

fn remove_from_sandbox(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut removal = read_name(&captured(captures, 0)?)?.describe();
    removal["command"] = json!("remove_agent_subscription");
    removal["place"] = json!(CONTAINER_PLACE);
    let fleet = world.fleet()?;
    world.left_login = fleet.run_on_machine(OWN_RUNNER_NAME, &removal)?;
    Ok(())
}

fn cancel_login(
    world: &mut AgentChoiceWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let cancelled = read_name(&captured(captures, 0)?)?;
    start_container_login(world, &cancelled)?;
    let stop = json!({ "command": "stop_agent_login" });
    world.fleet()?.run_on_machine(OWN_RUNNER_NAME, &stop)?;
    Ok(())
}

pub const SANDBOX_LOGIN_STEPS: &[StepDefinition<AgentChoiceWorld>] = &[
    StepDefinition {
        pattern: "the user logs in to {string} on {string}",
        handler: log_in_as_named,
    },
    StepDefinition {
        pattern: "{string} and {string} are logged in on {string} itself",
        handler: log_in_on_computer,
    },
    StepDefinition {
        pattern: "{string} looks which agents are logged in",
        handler: look_for_logins,
    },
    StepDefinition {
        pattern: "an older app kept the login of {string} on {string} itself",
        handler: keep_login_in_older_app,
    },
    StepDefinition {
        pattern: "{string} and {string} are logged in inside the sandbox \
                  with different accounts",
        handler: log_both_in,
    },
    StepDefinition {
        pattern: "{string} is logged in inside the sandbox",
        handler: log_one_in,
    },
    StepDefinition {
        pattern: "the user removes {string} from the sandbox",
        handler: remove_from_sandbox,
    },
    StepDefinition {
        pattern: "the user starts to log in to {string} there and cancels it",
        handler: cancel_login,
    },
];
