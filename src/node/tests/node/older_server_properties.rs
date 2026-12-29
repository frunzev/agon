use orchestration_api::work::{ForgottenWork, HeartbeatRequest};
use orchestration_core::identifiers::TaskId;
use orchestration_core::server_group::ServerGroup;
use orchestration_node::device_files::DeviceFiles;
use orchestration_runner::runner_server::RunnerServer;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;
use uuid::Uuid;

use crate::node_access_properties::access_node::open_node;
use crate::support::command_builders::{
    PreparedWorkspace, create_task_command, prepare_workspace,
};
use crate::support::group_strategies::group_strategy;
use crate::support::runner_access::{
    open_runner, sample_heartbeat, test_runtime,
};
use crate::support::test_device::{describe, fail, read_text};

const SERVER_CASES: u32 = 2;
const TERM_CASES: u32 = 32;
const MOST_HEARTBEATS: usize = 4;
const MOST_TERMS: usize = 6;

fn delete_new_task(prepared: &PreparedWorkspace) -> Result<TaskId, String> {
    let task = create_task_command(
        &prepared.workspace_id,
        &prepared.project_id,
        "details",
    );
    let created = prepared.device.run(&task)?;
    let task_id = read_text(&created, "/id")?;
    prepared.device.run(&json!({
        "command": "delete_task",
        "task_id": task_id,
    }))?;
    Ok(TaskId(Uuid::parse_str(&task_id).map_err(describe)?))
}

fn group_in_any_term() -> impl Strategy<Value = ServerGroup> {
    (group_strategy(), any::<u64>()).prop_map(|(mut group, number)| {
        if let Some(term) = group.term.as_mut() {
            term.number = number;
        }
        group
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SERVER_CASES))]

    #[test]
    fn test_announce_property_a_server_of_a_lower_term_removes_nothing(
        newer_term in 1_u64..,
        heartbeat_count in 1..MOST_HEARTBEATS,
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let deleted_task = delete_new_task(&prepared).map_err(fail)?;
        let runner = open_runner(&prepared).map_err(fail)?;
        let runtime = test_runtime().map_err(fail)?;
        let heartbeat = HeartbeatRequest {
            held_tasks: vec![deleted_task],
            ..sample_heartbeat()
        };
        let named = runtime
            .block_on(runner.send_heartbeat(&heartbeat))
            .map_err(fail)?;
        prop_assert_eq!(named.forgotten_tasks, vec![deleted_task]);

        let data_directory = prepared.device.data_directory.path();
        let device_files = DeviceFiles::open(data_directory).map_err(fail)?;
        device_files.raise_highest_term(newer_term).map_err(fail)?;
        for _ in 0..heartbeat_count {
            let answered = runtime
                .block_on(runner.send_heartbeat(&heartbeat))
                .map_err(fail)?;
            prop_assert_eq!(answered, ForgottenWork::default());
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TERM_CASES))]

    #[test]
    fn test_raise_highest_term_property_never_falls(
        seen_terms in vec(any::<u64>(), 1..MOST_TERMS),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let mut highest_term = 0;

        for seen_term in seen_terms {
            let device_files =
                DeviceFiles::open(data_directory.path()).map_err(fail)?;
            device_files.raise_highest_term(seen_term).map_err(fail)?;
            highest_term = highest_term.max(seen_term);
            let kept_term = device_files.load_highest_term().map_err(fail)?;
            prop_assert_eq!(kept_term, highest_term);
        }
    }

    #[test]
    fn test_remember_server_group_property_the_highest_term_stays_known(
        groups in vec(group_in_any_term(), 1..MOST_TERMS),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        let mut highest_term = 0;

        for group in &groups {
            node.remember_server_group(group).map_err(fail)?;
            highest_term = highest_term.max(group.term_number());
        }

        let kept_term =
            node.device_files().load_highest_term().map_err(fail)?;
        prop_assert_eq!(kept_term, highest_term);
    }
}
