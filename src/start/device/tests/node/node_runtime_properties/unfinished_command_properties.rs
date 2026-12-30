use std::fs;
use std::io::Write;
use std::process::Stdio;

use agon_modules::devices::DeviceFiles;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::property_failure::fail;
use crate::support::reply_and_host_properties::host_runs::{
    HostRun, describe_host, finish_host, parse_reply_lines,
    quiet_configuration,
};
use crate::support::runner_access::ClaimedRun;
use crate::support::runner_bridge_properties::damaged_device_records::damaged_account_strategy;
use crate::support::skill_and_signing_properties::unreadable_skill_desk::check_unreadable_skills;
use crate::support::test_device::{TestDevice, describe};

const DAMAGE_CASES: u32 = 2;
const PANIC_TEXT: &str = "panicked";

fn run_host_without_a_log(
    data_directory: &TempDir,
    commands: &[Value],
) -> Result<HostRun, String> {
    let mut described_host = describe_host(Stdio::piped());
    described_host.stderr(Stdio::piped());
    let mut host = described_host.spawn().map_err(describe)?;
    drop(host.stderr.take());

    let mut input = host.stdin.take().ok_or("the host has no input")?;
    let configuration = quiet_configuration(data_directory);
    writeln!(input, "{configuration}").map_err(describe)?;
    for command in commands {
        writeln!(input, "{command}").map_err(describe)?;
    }
    drop(input);
    finish_host(host)
}

fn copy_data_folder(data_directory: &TempDir) -> Result<TempDir, String> {
    let copied_folder = TempDir::new().map_err(describe)?;
    for entry in fs::read_dir(data_directory.path()).map_err(describe)? {
        let entry = entry.map_err(describe)?;
        if entry.path().is_file() {
            let copied_path = copied_folder.path().join(entry.file_name());
            fs::copy(entry.path(), copied_path).map_err(describe)?;
        }
    }
    Ok(copied_folder)
}

fn list_skills_without_a_log(
    claimed: &ClaimedRun,
) -> Result<Vec<Value>, String> {
    let prepared = &claimed.prepared;
    let commands = [
        json!({
            "command": "list_skills",
            "workspace_id": prepared.workspace_id,
        }),
        json!({ "command": "status" }),
    ];
    let copied_folder = copy_data_folder(&prepared.device.data_directory)?;
    let host_run = run_host_without_a_log(&copied_folder, &commands)?;
    parse_reply_lines(&host_run)
}

#[test]
fn test_handle_command_property_a_panicked_command_is_answered() {
    check_unreadable_skills(|claimed, _broken| {
        let replies = list_skills_without_a_log(claimed).map_err(fail)?;

        let [started, listed, status] = replies.as_slice() else {
            return Err(fail(format!("not three replies: {replies:?}")));
        };
        let problem = listed["error"].as_str().unwrap_or_default();
        prop_assert!(started.get("ok").is_some(), "{started}");
        prop_assert!(problem.contains(PANIC_TEXT), "{listed}");
        prop_assert!(status["ok"]["device_id"].is_string(), "{status}");
        Ok(())
    });
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DAMAGE_CASES))]

    #[test]
    fn test_handle_command_property_a_damaged_account_starts_no_runner(
        damaged in damaged_account_strategy(),
        command_name in "[a-z]{1,12}",
    ) {
        let device = TestDevice::start_runner(&json!({
            "labels": ["mac"],
            "slot_capacity": 1,
            "sandbox": { "kind": "local_process" },
        }))
        .map_err(fail)?;
        let record_path =
            device.data_directory.path().join(damaged.record_name);
        fs::write(record_path, &damaged.damaged_bytes).map_err(fail)?;

        let reply = device.send(&json!({ "command": command_name }));

        let files =
            DeviceFiles::open(device.data_directory.path()).map_err(fail)?;
        let problem = files.load_account().map_err(describe);
        prop_assert_eq!(
            problem.map(|_| ()),
            Err(reply["error"].as_str().unwrap_or_default().to_owned())
        );
    }
}
