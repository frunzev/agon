use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::requirements::agent_programs::install_agent;
use crate::support::requirements::communication_properties::MACHINE_PATTERN;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::waiting::wait_for;

const LOGIN_CASES: u32 = 1;
const NO_SHRINKING: u32 = 0;
const MOST_FAILED_LOGINS: usize = 2;
const GEMINI_PROGRAM: &str = "gemini";
const RUNNING_STATE: &str = "running";
const FAILED_STATE: &str = "failed";
const FINISHED_STATE: &str = "finished";
const ENTER_KEY: &str = "\r";
const STOPPED_PROBLEM: &str = "Gemini CLI stopped with code 1";

fn log_in_with(
    fleet: &mut Fleet,
    machine_name: &str,
    code: &str,
) -> Result<Value, String> {
    fleet.run_on_machine(
        machine_name,
        &json!({
            "command": "start_agent_login",
            "agent": "gemini_cli",
            "place": "local_process",
        }),
    )?;
    fleet.run_on_machine(
        machine_name,
        &json!({
            "command": "type_agent_login",
            "keys": format!("{code}{ENTER_KEY}"),
        }),
    )?;
    let reading = json!({ "command": "read_agent_login" });
    wait_for(CLAIM_LIMIT, "the login to end", || {
        let login = fleet.run_on_machine(machine_name, &reading)?;
        Ok((login["state"] != RUNNING_STATE).then_some(login))
    })
}

fn log_in_after_failures(
    machine_name: &str,
    failed_logins: usize,
    code: &str,
) -> Result<(Vec<Value>, Value), String> {
    let mut fleet = Fleet::start()?;
    fleet.pair_runner(machine_name)?;
    install_agent(fleet.runner(machine_name)?.home.path(), GEMINI_PROGRAM)?;

    let mut failures = Vec::new();
    for _ in 0..failed_logins {
        failures.push(log_in_with(&mut fleet, machine_name, "")?);
    }
    let ending = log_in_with(&mut fleet, machine_name, code)?;
    Ok((failures, ending))
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: LOGIN_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_stop_once_logged_in_property_a_login_may_end_by_itself(
        machine_name in MACHINE_PATTERN,
        failed_logins in 1..=MOST_FAILED_LOGINS,
        code in "[a-z0-9]{1,20}",
    ) {
        let outcome =
            log_in_after_failures(&machine_name, failed_logins, &code);

        let (failures, ending) = outcome.map_err(TestCaseError::fail)?;
        for failure in failures {
            prop_assert_eq!(&failure["state"], FAILED_STATE);
            prop_assert_eq!(&failure["problem"], STOPPED_PROBLEM);
        }
        prop_assert_eq!(&ending["state"], FINISHED_STATE);
        prop_assert_eq!(&ending["problem"], &Value::Null);
    }
}
