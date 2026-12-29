use std::io;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use orchestration_hub::egress_proxy::EgressProxy;
use orchestration_hub::local_process_guard::guard_local_process;
use orchestration_hub::piped_process::start_piped_process;
use orchestration_hub::process_supervisor::{RunningProcess, start_process};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use tokio::runtime::Runtime;

use super::guarded_folders::{command_of, prepare_folders, to_case_error};

const END_CASES: u32 = 12;
const WORK: &str = "sleep 30 & wait";
const END_LIMIT: Duration = Duration::from_secs(5);
const CHECK_PAUSE: Duration = Duration::from_millis(50);
const SIGNALS: [&str; 4] = ["-HUP", "-INT", "-TERM", "-KILL"];

fn find_marked_programs(marker: &str) -> io::Result<Vec<String>> {
    let found = Command::new("pgrep").args(["-f", marker]).output()?;
    let listed = String::from_utf8_lossy(&found.stdout);
    Ok(listed.lines().map(str::to_owned).collect())
}

fn wait_until_all_ended(marker: &str) -> io::Result<Vec<String>> {
    let deadline = Instant::now() + END_LIMIT;
    loop {
        let survivors = find_marked_programs(marker)?;
        if survivors.is_empty() || Instant::now() > deadline {
            return Ok(survivors);
        }
        thread::sleep(CHECK_PAUSE);
    }
}

fn end_outer_program(
    mut process: RunningProcess,
    marker: &str,
    signal: &str,
) -> Result<(), TestCaseError> {
    let programs = find_marked_programs(marker)?;
    let outer = programs
        .first()
        .ok_or_else(|| to_case_error("the sandbox never started"))?;
    Command::new("/bin/kill").args([signal, outer]).status()?;
    process.wait_for_exit().map_err(to_case_error)?;
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(END_CASES))]

    #[test]
    fn test_guard_with_bubblewrap_property_nothing_outlives_its_end(
        marker in "[a-z]{24}",
        is_in_terminal: bool,
        milliseconds_of_work in 0_u64..500,
        signal in option::of(select(SIGNALS.to_vec())),
    ) {
        let runtime = Runtime::new()?;
        let proxy = runtime.block_on(EgressProxy::start(&[]))?;
        let mut folders = prepare_folders("home", 0)?;
        folders.guard.proxy_port = proxy.port();
        folders.guard.proxy_socket = proxy.socket();
        let arguments = ["-c", WORK, "sh", &marker].map(str::to_owned);
        let command = guard_local_process(
            &command_of("/bin/sh", &arguments),
            &folders.mounts,
            &folders.guard,
        )?;
        let process = if is_in_terminal {
            start_process(&command).map_err(to_case_error)?
        } else {
            start_piped_process(&command).map_err(to_case_error)?.process
        };
        thread::sleep(Duration::from_millis(milliseconds_of_work));

        match signal {
            Some(signal) => end_outer_program(process, &marker, signal)?,
            None => drop(process),
        }

        let survivors = wait_until_all_ended(&marker)?;
        prop_assert!(survivors.is_empty(), "still running: {survivors:?}");
    }
}
