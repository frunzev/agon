use std::fs;
use std::path::Path;

use orchestration_api::work::HeartbeatRequest;
use orchestration_core::server_group::ServerGroup;
use orchestration_node::device_files::DeviceFiles;
use orchestration_runner::runner_server::RunnerServer;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use crate::support::command_builders::prepare_workspace;
use crate::support::runner_access::{
    open_runner, sample_heartbeat, test_runtime,
};
use crate::support::test_device::{describe, fail};

const SERVER_GROUP_FILE_NAME: &str = "server-group.json";
const MOST_SLOTS: u32 = 8;
const HEARTBEAT_CASES: u32 = 2;

fn heartbeat_strategy() -> impl Strategy<Value = HeartbeatRequest> {
    (1..MOST_SLOTS)
        .prop_flat_map(|slots_total| (Just(slots_total), 0..=slots_total))
        .prop_map(|(slots_total, slots_busy)| HeartbeatRequest {
            slots_total,
            slots_busy,
            ..sample_heartbeat()
        })
}

fn read_stored_group(
    data_directory: &Path,
) -> Result<Option<ServerGroup>, String> {
    let device_files = DeviceFiles::open(data_directory).map_err(describe)?;
    device_files.load_server_group().map_err(describe)
}

#[test]
fn test_send_heartbeat_property_stores_the_group_of_the_app_server() {
    let Ok(prepared) = prepare_workspace() else {
        panic!("the workspace is prepared");
    };
    let Ok(runtime) = test_runtime() else {
        panic!("the runtime starts");
    };
    let Ok(runner) = open_runner(&prepared) else {
        panic!("the runner bridge opens");
    };
    let data_directory = prepared.device.data_directory.path();
    let group_path = data_directory.join(SERVER_GROUP_FILE_NAME);
    let mut test_runner = TestRunner::new(Config::with_cases(HEARTBEAT_CASES));

    let outcome = test_runner.run(&heartbeat_strategy(), |heartbeat| {
        if group_path.exists() {
            fs::remove_file(&group_path).map_err(fail)?;
        }
        let sending = runner.send_heartbeat(&heartbeat);
        runtime.block_on(sending).map_err(fail)?;
        let stored = read_stored_group(data_directory).map_err(fail)?;
        prop_assert_eq!(stored, Some(ServerGroup::default()));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
