use std::fs;
use std::net::{Ipv4Addr, TcpListener};
use std::path::Path;
use std::sync::mpsc::Receiver;

use agon_start_device::node_runtime::NodeRuntime;
use proptest::prelude::*;
use serde_json::Value;

use crate::node_leftover_properties::asked_paths::record_request_lines;
use crate::support::node_leftover_properties::groupless_hosting::prepare_hosted_data_without_group;
use crate::support::node_leftover_properties::hosting_problem_steps::{
    HostedData, HostingFailure, hosting_failure_strategy, read_status_on,
};
use crate::support::property_failure::fail;
use crate::support::server_hosting_backup_properties::runtime_steps::{
    hosted_record_in, start_runtime,
};
use crate::support::test_device::describe;

const ASKING_CASES: u32 = 4;
const HEALTH_REQUEST_START: &str = "GET /health ";
const MOST_READS: usize = 3;

#[derive(Debug)]
struct RecordedDevice {
    _hosted: HostedData,
    runtime: NodeRuntime,
    request_lines: Receiver<String>,
}

fn start_beside_recorder(
    change_record: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<RecordedDevice, String> {
    let hosted = prepare_hosted_data_without_group()?;
    let data_directory = hosted.data_directory.path();
    change_record(&hosted_record_in(data_directory)).map_err(describe)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, hosted.port))
        .map_err(describe)?;
    let request_lines = record_request_lines(listener);
    let runtime = start_runtime(data_directory, hosted.port)?;
    Ok(RecordedDevice {
        _hosted: hosted,
        runtime,
        request_lines,
    })
}

fn start_after(failure: &HostingFailure) -> Result<RecordedDevice, String> {
    start_beside_recorder(|record_path| match failure {
        HostingFailure::TakenPort => Ok(()),
        HostingFailure::DamagedRecord(damaged_bytes) => {
            fs::write(record_path, damaged_bytes)
        }
    })
}

fn count_health_requests(device: &RecordedDevice) -> usize {
    device
        .request_lines
        .try_iter()
        .filter(|line| line.starts_with(HEALTH_REQUEST_START))
        .count()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ASKING_CASES))]

    #[test]
    fn test_describe_status_property_a_server_that_failed_is_not_asked(
        failure in hosting_failure_strategy(),
        read_count in 1..=MOST_READS,
    ) {
        let device = start_after(&failure).map_err(fail)?;

        for _ in 0..read_count {
            let status = read_status_on(&device.runtime).map_err(fail)?;
            prop_assert!(status["hosting_problem"].is_string());
            prop_assert!(status["account"].is_object());
            prop_assert_eq!(&status["server_reachable"], &Value::Bool(false));
        }

        prop_assert_eq!(count_health_requests(&device), 0);
    }

    #[test]
    fn test_describe_status_property_without_a_problem_the_server_is_asked(
        read_count in 1..=MOST_READS,
    ) {
        let device = start_beside_recorder(|record_path| {
            fs::remove_file(record_path)
        })
        .map_err(fail)?;

        for _ in 0..read_count {
            let status = read_status_on(&device.runtime).map_err(fail)?;
            prop_assert_eq!(&status["hosting_problem"], &Value::Null);
        }

        prop_assert_eq!(count_health_requests(&device), read_count);
    }
}
