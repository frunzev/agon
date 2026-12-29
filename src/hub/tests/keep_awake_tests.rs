#[cfg(not(target_os = "macos"))]
use std::fs;
use std::process::Command;
#[cfg(target_os = "macos")]
use std::process::{Child, Stdio};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use orchestration_hub::keep_awake::KeepAwakeGuard;
use orchestration_hub::keep_awake_command::{
    OperatingSystem, describe_keep_awake_command,
};
use proptest::prelude::*;
use proptest::sample::{Index, select};

const KEEP_AWAKE_CASES: u32 = 4;
const LARGEST_GUARD_COUNT: usize = 4;
#[cfg(target_os = "macos")]
const POWER_SETTINGS_PROGRAM: &str = "/usr/bin/pmset";
#[cfg(target_os = "macos")]
const ASSERTION_START: &str = "pid ";
#[cfg(target_os = "macos")]
const GUARDED_PROCESS_LABEL: &str = "on behalf of Process ID";
#[cfg(target_os = "macos")]
const IDLE_SLEEP_ASSERTION: &str = "PreventUserIdleSystemSleep";
#[cfg(not(target_os = "macos"))]
const INHIBITOR_PROGRAM: &str = "/usr/bin/systemd-inhibit";
#[cfg(not(target_os = "macos"))]
const KEEPER_NAME: &str = "Agon";
#[cfg(not(target_os = "macos"))]
const PARENT_LABEL: &str = "PPid:";
#[cfg(not(target_os = "macos"))]
const IDLE_SLEEP_ASSERTION: &str = " idle ";
const WAITING_PROGRAM: &str = "/bin/cat";
const TIME_LIMIT: Duration = Duration::from_secs(20);
const TIME_BETWEEN_LOOKS: Duration = Duration::from_millis(20);
const KEEPS_THE_STATE: u32 = 0x8000_0000;
const NEEDS_THE_SYSTEM: u32 = 0x0000_0001;

static POWER_ASSERTIONS: Mutex<()> = Mutex::new(());

#[cfg(target_os = "macos")]
fn list_assertions_for(process_id: u32) -> Result<Vec<String>, TestCaseError> {
    let output = Command::new(POWER_SETTINGS_PROGRAM)
        .args(["-g", "assertions"])
        .output()?;
    let listing = String::from_utf8_lossy(&output.stdout);
    let guarded_process = format!("{GUARDED_PROCESS_LABEL} {process_id}");
    let mut latest_assertion = "";
    let mut assertions = Vec::new();
    for line in listing.lines() {
        let shown = line.trim();
        if shown.starts_with(ASSERTION_START) {
            latest_assertion = shown;
        }
        if shown.ends_with(&guarded_process) {
            assertions.push(latest_assertion.to_owned());
        }
    }
    Ok(assertions)
}

#[cfg(not(target_os = "macos"))]
fn list_assertions_for(process_id: u32) -> Result<Vec<String>, TestCaseError> {
    let output = Command::new(INHIBITOR_PROGRAM)
        .args(["--list", "--no-legend"])
        .output()?;
    let listing = String::from_utf8_lossy(&output.stdout);
    let mut assertions = Vec::new();
    for line in listing.lines() {
        let columns: Vec<&str> = line.split_whitespace().collect();
        if let [KEEPER_NAME, _user_id, _user, keeper_id, ..] = columns[..]
            && find_parent(keeper_id) == Some(process_id)
        {
            assertions.push(line.to_owned());
        }
    }
    Ok(assertions)
}

#[cfg(not(target_os = "macos"))]
fn find_parent(process_id: &str) -> Option<u32> {
    let status = fs::read_to_string(format!("/proc/{process_id}/status"));
    let status = status.ok()?;
    let parent = status
        .lines()
        .find_map(|line| line.strip_prefix(PARENT_LABEL))?;
    parent.trim().parse().ok()
}

fn wait_for_assertions(
    process_id: u32,
    expected_count: usize,
) -> Result<Vec<String>, TestCaseError> {
    let latest_moment = Instant::now() + TIME_LIMIT;
    loop {
        let assertions = list_assertions_for(process_id)?;
        let has_expected_count = assertions.len() == expected_count;
        if has_expected_count || Instant::now() > latest_moment {
            return Ok(assertions);
        }
        thread::sleep(TIME_BETWEEN_LOOKS);
    }
}

#[cfg(target_os = "macos")]
fn ends_by_itself(program: &mut Child) -> Result<bool, TestCaseError> {
    let latest_moment = Instant::now() + TIME_LIMIT;
    while Instant::now() < latest_moment {
        if program.try_wait()?.is_some() {
            return Ok(true);
        }
        thread::sleep(TIME_BETWEEN_LOOKS);
    }
    program.kill()?;
    program.wait()?;
    Ok(false)
}

fn acquire_guards(count: usize) -> Result<Vec<KeepAwakeGuard>, TestCaseError> {
    let mut guards = Vec::new();
    for _ in 0..count {
        guards.push(KeepAwakeGuard::acquire()?);
    }
    Ok(guards)
}

fn any_system() -> impl Strategy<Value = OperatingSystem> {
    select(vec![
        OperatingSystem::MacOs,
        OperatingSystem::Linux,
        OperatingSystem::Windows,
    ])
}

proptest! {
    #[test]
    fn test_describe_keep_awake_command_property_each_system_has_its_program(
        system in any_system(),
        process_id in any::<u32>(),
    ) {
        let command = describe_keep_awake_command(system, process_id);

        let expected_program = match system {
            OperatingSystem::MacOs => "/usr/bin/caffeinate",
            OperatingSystem::Linux => "/usr/bin/systemd-inhibit",
            OperatingSystem::Windows => "powershell.exe",
        };
        prop_assert_eq!(command.program, expected_program);
        prop_assert!(command.environment.is_empty());
        prop_assert_eq!(command.working_directory, None);
        for argument in &command.arguments {
            prop_assert!(!argument.contains('\n'));
            prop_assert!(!argument.contains("  "));
        }
    }

    #[test]
    fn test_describe_keep_awake_command_property_the_mac_watches_the_process(
        process_id in any::<u32>(),
    ) {
        let system = OperatingSystem::MacOs;

        let command = describe_keep_awake_command(system, process_id);

        let process_name = process_id.to_string();
        prop_assert_eq!(command.arguments, ["-i", "-w", &process_name]);
    }

    #[test]
    fn test_describe_keep_awake_command_property_linux_waits_for_a_reader(
        process_id in any::<u32>(),
    ) {
        let system = OperatingSystem::Linux;

        let command = describe_keep_awake_command(system, process_id);

        let (reader, options) = command
            .arguments
            .split_last()
            .ok_or_else(|| TestCaseError::fail("no arguments"))?;
        prop_assert_eq!(reader, WAITING_PROGRAM);
        for option in ["--what=idle", "--mode=block", "--who=Agon"] {
            prop_assert!(options.iter().any(|given| given == option));
        }
        prop_assert!(options.iter().all(|given| given.starts_with("--")));
    }

    #[test]
    fn test_describe_keep_awake_command_property_windows_calls_then_waits(
        process_id in any::<u32>(),
    ) {
        let system = OperatingSystem::Windows;

        let command = describe_keep_awake_command(system, process_id);

        let script = command.arguments.concat();
        let state = KEEPS_THE_STATE | NEEDS_THE_SYSTEM;
        let call = format!("SetThreadExecutionState([uint32]{state});");
        let called_at = script.find(&call);
        let waits_at = script.find("[Console]::In.ReadToEnd()");
        prop_assert!(called_at.is_some());
        prop_assert!(called_at < waits_at);
        prop_assert_eq!(script.matches('\'').count(), 2);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEEP_AWAKE_CASES))]

    #[cfg(target_os = "macos")]
    #[test]
    fn test_describe_keep_awake_command_property_mac_program_ends_with_it(
        process_count in 1..=LARGEST_GUARD_COUNT,
    ) {
        let mut started = Vec::new();
        for _ in 0..process_count {
            let guarded = Command::new(WAITING_PROGRAM)
                .stdin(Stdio::piped())
                .spawn()?;
            let system = OperatingSystem::MacOs;
            let command = describe_keep_awake_command(system, guarded.id());
            let keeper = Command::new(command.program)
                .args(command.arguments)
                .spawn()?;
            started.push((guarded, keeper));
        }

        for (mut guarded, mut keeper) in started {
            let held = wait_for_assertions(guarded.id(), 1)?;
            guarded.kill()?;
            guarded.wait()?;

            prop_assert!(ends_by_itself(&mut keeper)?);
            prop_assert_eq!(held.len(), 1);
        }
    }

    #[test]
    fn test_acquire_property_holds_one_assertion_per_guard(
        guard_count in 1..=LARGEST_GUARD_COUNT,
    ) {
        let _serialized = POWER_ASSERTIONS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let own_process_id = std::process::id();

        let guards = acquire_guards(guard_count)?;
        let held = wait_for_assertions(own_process_id, guard_count)?;
        drop(guards);
        let released = wait_for_assertions(own_process_id, 0)?;

        prop_assert_eq!(held.len(), guard_count);
        prop_assert_eq!(released.len(), 0);
        for assertion in held {
            let is_idle_sleep = assertion.contains(IDLE_SLEEP_ASSERTION);
            prop_assert!(is_idle_sleep, "{assertion}");
        }
    }

    #[test]
    fn test_acquire_property_releases_in_any_drop_order(
        guard_count in 1..=LARGEST_GUARD_COUNT,
        drop_choices in proptest::collection::vec(any::<Index>(), 4),
    ) {
        let _serialized = POWER_ASSERTIONS
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let own_process_id = std::process::id();
        let mut guards = acquire_guards(guard_count)?;
        wait_for_assertions(own_process_id, guard_count)?;

        for choice in drop_choices.iter().take(guard_count) {
            let dropped = guards.remove(choice.index(guards.len()));
            drop(dropped);
            let held = wait_for_assertions(own_process_id, guards.len())?;
            prop_assert_eq!(held.len(), guards.len());
        }
    }
}
