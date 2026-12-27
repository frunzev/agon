use std::time::{Duration, Instant};

use proptest::prelude::*;
use proptest::test_runner::Config;

use crate::local_join_attempt_properties::silent_server::SilentServer;
use crate::support::hosting_steps::NO_SERVER_ACCEPTED_CODE;
use crate::support::pairing_code_samples::displayed_code_strategy;
use crate::support::pairing_steps::join_on_local_network;
use crate::support::test_device::{TestDevice, fail};

const SEARCH_LIMIT: Duration = Duration::from_secs(30);
const SEARCH_SLACK: Duration = Duration::from_secs(8);
const BUSY_SERVER_COUNT: usize = 8;

fn busy_cases() -> Config {
    Config {
        cases: 1,
        max_shrink_iters: 0,
        ..Config::default()
    }
}

fn start_busy_network() -> Result<Vec<SilentServer>, TestCaseError> {
    let mut silent_servers = Vec::new();
    for _ in 0..BUSY_SERVER_COUNT {
        silent_servers.push(SilentServer::start().map_err(fail)?);
    }
    Ok(silent_servers)
}

fn search_on_busy_network(
    code: &str,
) -> Result<(TestDevice, Duration, Vec<SilentServer>), TestCaseError> {
    let silent_servers = start_busy_network()?;
    let joining = TestDevice::start().map_err(fail)?;
    let started = Instant::now();

    let joined = join_on_local_network(&joining, code);
    let searched_for = started.elapsed();

    prop_assert_eq!(joined, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
    Ok((joining, searched_for, silent_servers))
}

proptest! {
    #![proptest_config(busy_cases())]

    #[test]
    fn test_join_server_on_local_network_property_a_busy_search_ends_in_time(
        code in displayed_code_strategy(),
    ) {
        let (_joining, searched_for, _silent_servers) =
            search_on_busy_network(&code)?;

        let allowed = SEARCH_LIMIT + SEARCH_SLACK;
        prop_assert!(searched_for <= allowed, "{:?}", searched_for);
    }
}
