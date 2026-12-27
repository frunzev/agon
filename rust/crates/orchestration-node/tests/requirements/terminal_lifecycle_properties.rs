use proptest::prelude::*;
use serde_json::json;

use crate::communication_properties::{MACHINE_PATTERN, PROPERTY_CASES};
use crate::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::project_files_world::wait_until_reachable;
use crate::scenario_variation::distinct_values;
use crate::terminal_shells::{OpenedShell, wait_until_process_ends};
use crate::terminal_world::describe_opening;

const TWO_MACHINES: &[&str] = &[MACHINE_PATTERN, MACHINE_PATTERN];
const CLIENT_ROLE: &str = "client";
const MOST_OPEN_SHELLS: usize = 8;
const FULL_RUNNER_PROBLEM: &str = "already has 8 open terminals";
const OPENED_AFTER_REVOKING: &str = "a revoked client opened a terminal";
const CLOSED_PROBLEM: &str = "the terminal is closed";
const TOO_LONG_PROBLEM: &str = "the typed text is too long";
const INTERRUPT_KEY: &str = "\u{3}";
const NO_SHRINKING: u32 = 0;

fn start_reachable_runner(runner_name: &str) -> Result<Fleet, String> {
    let mut fleet = Fleet::start()?;
    fleet.pair_runner(runner_name)?;
    wait_until_reachable(&fleet, runner_name)?;
    Ok(fleet)
}

fn open_shell_on_second_client(
    machine_names: &[String],
) -> Result<(Fleet, OpenedShell, String), String> {
    let mut fleet = start_reachable_runner(&machine_names[0])?;
    fleet.pair_machine(&machine_names[1], CLIENT_ROLE)?;
    wait_until_reachable(&fleet, &machine_names[1])?;
    let shell =
        OpenedShell::open(&mut fleet, &machine_names[1], &machine_names[0])?;
    let process_id = shell.read_process_id(&mut fleet)?;
    Ok((fleet, shell, process_id))
}

fn check_closing_ends_the_shell(runner_name: &str) -> Result<(), String> {
    let mut fleet = start_reachable_runner(runner_name)?;
    let shell =
        OpenedShell::open(&mut fleet, CLIENT_DEVICE_NAME, runner_name)?;
    let process_id = shell.read_process_id(&mut fleet)?;
    shell.close(&mut fleet)?;
    wait_until_process_ends(&process_id)?;
    let typed_after = shell.type_line(&mut fleet, "echo late");
    expect_problem(typed_after, CLOSED_PROBLEM)
}

fn check_lost_link_ends_the_shell(
    machine_names: &[String],
) -> Result<(), String> {
    let (mut fleet, _shell, process_id) =
        open_shell_on_second_client(machine_names)?;
    fleet.runner_mut(&machine_names[1])?.kill();
    wait_until_process_ends(&process_id)
}

fn check_revoked_client_loses_the_shell(
    machine_names: &[String],
) -> Result<(), String> {
    let (mut fleet, shell, process_id) =
        open_shell_on_second_client(machine_names)?;
    let client_id = fleet.runner(&machine_names[1])?.device_id.clone();
    let revoking =
        json!({ "command": "revoke_device", "device_id": client_id });
    fleet.run(&revoking)?;

    wait_until_process_ends(&process_id)?;
    shell.wait_for_end(&mut fleet)?;
    let opened_again =
        OpenedShell::open(&mut fleet, &machine_names[1], &machine_names[0]);
    match opened_again {
        Ok(_) => Err(OPENED_AFTER_REVOKING.to_owned()),
        Err(_) => Ok(()),
    }
}

fn check_open_shells_are_bounded(runner_name: &str) -> Result<(), String> {
    let mut fleet = start_reachable_runner(runner_name)?;
    let mut shells = Vec::new();
    for _ in 0..MOST_OPEN_SHELLS {
        shells.push(OpenedShell::open(
            &mut fleet,
            CLIENT_DEVICE_NAME,
            runner_name,
        )?);
    }
    let one_more =
        OpenedShell::open(&mut fleet, CLIENT_DEVICE_NAME, runner_name);
    expect_problem(one_more.map(drop), FULL_RUNNER_PROBLEM)?;

    let process_id = shells[0].read_process_id(&mut fleet)?;
    shells[0].close(&mut fleet)?;
    wait_until_process_ends(&process_id)?;
    OpenedShell::open(&mut fleet, CLIENT_DEVICE_NAME, runner_name).map(drop)
}

fn check_shell_keys(
    runner_name: &str,
    columns: u16,
    rows: u16,
) -> Result<(), String> {
    let mut fleet = start_reachable_runner(runner_name)?;
    let shell =
        OpenedShell::open(&mut fleet, CLIENT_DEVICE_NAME, runner_name)?;
    expect_problem(shell.type_too_much(&mut fleet), TOO_LONG_PROBLEM)?;
    shell.resize(&mut fleet, columns, rows)?;
    shell.type_line(&mut fleet, "echo size $(stty size)")?;
    let expected_size = format!("size {rows} {columns}");
    shell.wait_for_line_starting_with(&mut fleet, &expected_size)?;

    shell.type_line(&mut fleet, "echo waiting; sleep 600")?;
    shell.wait_for_line_starting_with(&mut fleet, "waiting")?;
    shell.type_keys(&mut fleet, INTERRUPT_KEY)?;
    shell.type_line(&mut fleet, "echo free")?;
    shell.wait_for_line_starting_with(&mut fleet, "free")?;
    shell.type_line(&mut fleet, "exit")?;
    shell.wait_for_end(&mut fleet).map(drop)
}

fn check_own_runner_opens_a_shell(machine_name: &str) -> Result<(), String> {
    let mut fleet = Fleet::start()?;
    fleet.pair_machine(machine_name, "client_and_runner")?;
    wait_until_reachable(&fleet, machine_name)?;
    let own_id = fleet.runner(machine_name)?.device_id.clone();
    let opening = describe_opening(&own_id);
    let shell = OpenedShell::open_with(&mut fleet, machine_name, &opening)?;
    let process_id = shell.read_process_id(&mut fleet)?;
    shell.close(&mut fleet)?;
    wait_until_process_ends(&process_id)
}

fn expect_problem(
    outcome: Result<(), String>,
    expected_text: &str,
) -> Result<(), String> {
    match outcome {
        Err(problem) if problem.contains(expected_text) => Ok(()),
        other => Err(format!("{expected_text:?} expected, got {other:?}")),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: PROPERTY_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_close_terminal_property_ends_the_shell(
        runner_name in MACHINE_PATTERN,
    ) {
        prop_assert_eq!(check_closing_ends_the_shell(&runner_name), Ok(()));
    }

    #[test]
    fn test_serve_terminal_property_a_lost_link_ends_the_shell(
        machine_names in distinct_values(TWO_MACHINES),
    ) {
        let outcome = check_lost_link_ends_the_shell(&machine_names);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_wait_for_lost_trust_property_a_revoked_client_is_cut_off(
        machine_names in distinct_values(TWO_MACHINES),
    ) {
        let outcome = check_revoked_client_loses_the_shell(&machine_names);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_shell_desk_open_property_open_shells_are_bounded(
        runner_name in MACHINE_PATTERN,
    ) {
        prop_assert_eq!(check_open_shells_are_bounded(&runner_name), Ok(()));
    }

    #[test]
    fn test_follow_requests_property_keys_and_sizes_reach_the_shell(
        runner_name in MACHINE_PATTERN,
        columns in 60_u16..200,
        rows in 10_u16..60,
    ) {
        let outcome = check_shell_keys(&runner_name, columns, rows);
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_open_own_shell_property_needs_no_link(
        machine_name in MACHINE_PATTERN,
    ) {
        prop_assert_eq!(check_own_runner_opens_a_shell(&machine_name), Ok(()));
    }
}
