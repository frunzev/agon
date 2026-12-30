use std::sync::Arc;
use std::time::Duration;

use agon_modules::tasks::{RunnerIntervals, run_runner_loop};
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::Builder;
use tokio::time::sleep;

use crate::run_task::device::runner::running::runner_loop_runs::CountingExecutor;
use crate::support::runner::fake_agent::{
    local_configuration, prepare_agent_folders,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::support::{TestResult, to_case_error};

const RARE_CLAIM: Duration = Duration::from_secs(3600);
const REPORTING_TIME: Duration = Duration::from_millis(1);

fn count_reports_after_checks(pauses: &[u64]) -> TestResult<Vec<usize>> {
    let folders = prepare_agent_folders()?;
    let mut configuration = local_configuration(&folders, 1)?;
    configuration.intervals = RunnerIntervals::claiming_every(RARE_CLAIM);
    let server = Arc::new(FakeServer::with_queue(Vec::new()));
    let watched_server = Arc::clone(&server);
    let mut counts = Vec::new();
    let checking = async {
        sleep(REPORTING_TIME).await;
        counts.push(watched_server.heartbeats().len());
        for pause in pauses {
            sleep(Duration::from_secs(*pause)).await;
            watched_server.login_checks.notify_one();
            sleep(REPORTING_TIME).await;
            counts.push(watched_server.heartbeats().len());
        }
    };

    let runtime = Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()?;
    runtime.block_on(run_runner_loop(
        server,
        Arc::new(CountingExecutor::default()),
        &configuration,
        checking,
    ))?;
    Ok(counts)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(16))]

    #[test]
    fn test_runner_loop_property_reports_each_login_check_at_once(
        pauses in vec(1_u64..600, 0..6),
    ) {
        let counts =
            count_reports_after_checks(&pauses).map_err(to_case_error)?;

        let one_more_each_time: Vec<usize> = (1..=pauses.len() + 1).collect();
        prop_assert_eq!(counts, one_more_each_time);
    }
}
