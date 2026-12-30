use agon_modules::devices::{DeviceFiles, MOST_MISSED_TERMS, ServerGroup};
use agon_modules::tasks::{ForgottenWork, HeartbeatRequest, RunnerServer};
use agon_shared::ids::TaskId;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;
use uuid::Uuid;

use crate::support::address_strategies::server_address_strategy;
use crate::support::command_builders::{
    PreparedWorkspace, create_task_command, prepare_workspace,
};
use crate::support::error_description::describe;
use crate::support::group_strategies::group_strategy;
use crate::support::json_text::read_text;
use crate::support::node_access_properties::access_node::{
    open_node, remember_address,
};
use crate::support::property_failure::fail;
use crate::support::runner_access::{
    open_runner, sample_heartbeat, test_runtime,
};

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

fn term_near_or_far() -> impl Strategy<Value = u64> {
    prop_oneof![
        0..=MOST_MISSED_TERMS,
        0..=MOST_MISSED_TERMS * 3,
        any::<u64>(),
    ]
}

fn group_in_any_term() -> impl Strategy<Value = ServerGroup> {
    (group_strategy(), term_near_or_far()).prop_map(|(mut group, number)| {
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
    fn test_remember_server_group_property_follows_only_possible_terms(
        groups in vec(group_in_any_term(), 1..MOST_TERMS),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        let mut newest: Option<ServerGroup> = None;

        for group in groups {
            let outcome = node.remember_server_group(&group);

            let known_term =
                newest.as_ref().map_or(0, ServerGroup::term_number);
            let offered_term = group.term_number();
            let is_possible = newest.is_none()
                || offered_term <= known_term.saturating_add(MOST_MISSED_TERMS);
            prop_assert_eq!(outcome.is_ok(), is_possible);
            if is_possible && offered_term >= known_term {
                newest = Some(group);
            }
            let saved =
                node.device_files().load_server_group().map_err(fail)?;
            let kept_term =
                node.device_files().load_highest_term().map_err(fail)?;
            let newest_term =
                newest.as_ref().map_or(0, ServerGroup::term_number);
            prop_assert_eq!(&saved, &newest);
            prop_assert_eq!(kept_term, newest_term);
        }
    }

    #[test]
    fn test_remember_app_server_property_a_new_account_starts_without_a_group(
        earlier in group_in_any_term(),
        later in group_in_any_term(),
        address in server_address_strategy(),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        node.remember_server_group(&earlier).map_err(fail)?;

        remember_address(&node, &address)?;

        let current = node.find_current_server_address().map_err(fail)?;
        prop_assert_eq!(current, address);
        node.remember_server_group(&later).map_err(fail)?;
        let saved = node.device_files().load_server_group().map_err(fail)?;
        prop_assert_eq!(saved, Some(later));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TERM_CASES))]

    #[test]
    fn test_replace_removed_group_property_only_the_new_term_counts(
        removed in group_in_any_term(),
        next in group_in_any_term(),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let node = open_node(&data_directory).map_err(fail)?;
        node.remember_server_group(&removed).map_err(fail)?;

        node.replace_removed_group(&next).map_err(fail)?;

        let files = node.device_files();
        let kept_term = files.load_highest_term().map_err(fail)?;
        prop_assert_eq!(kept_term, next.term_number());
        prop_assert_eq!(files.load_server_group().map_err(fail)?, Some(next));
    }
}
