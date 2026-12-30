use std::time::{Duration, Instant};

use agon_start_device::node_runtime::NodeRuntime;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::bare_node::configure_bare_node;
use crate::support::node_leftover_properties::hosting_problem_steps::read_status_on;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;
use crate::support::test_server::TestServer;

const CLOSING_CASES: u32 = 2;
const MOST_RESTARTS: usize = 3;
const DROP_LIMIT: Duration = Duration::from_secs(8);
const WORKSPACE_NAME: &str = "acme";

fn start_runtime(
    data_directory: &TempDir,
) -> Result<NodeRuntime, TestCaseError> {
    let configuration = configure_bare_node(data_directory.path());
    NodeRuntime::start_on_hardware(&configuration, None).map_err(fail)
}

fn measure_drop(runtime: NodeRuntime) -> Duration {
    let stopping_started = Instant::now();
    drop(runtime);
    stopping_started.elapsed()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CLOSING_CASES))]

    #[test]
    fn test_node_runtime_drop_property_a_web_server_drops_quickly(
        _seed in any::<u8>(),
    ) {
        let server = TestServer::start().map_err(fail)?;
        let device = TestDevice::start().map_err(fail)?;
        device.create_account(&server, WORKSPACE_NAME).map_err(fail)?;

        let stopping_time = measure_drop(device.runtime);

        prop_assert!(stopping_time < DROP_LIMIT, "{:?}", stopping_time);
    }

    #[test]
    fn test_node_runtime_drop_property_each_restart_has_a_peer_side(
        restart_count in 1..=MOST_RESTARTS,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;

        for _ in 0..restart_count {
            let runtime = start_runtime(&data_directory)?;
            let status = read_status_on(&runtime).map_err(fail)?;
            let stopping_time = measure_drop(runtime);

            prop_assert!(status["peer"].is_object(), "{}", status);
            prop_assert!(stopping_time < DROP_LIMIT, "{:?}", stopping_time);
        }
    }
}
