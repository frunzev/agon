use proptest::test_runner::TestCaseError;
use tokio::runtime::{Builder, Runtime};

use crate::support::property_failure::fail;

pub fn build_paused_runtime() -> Result<Runtime, TestCaseError> {
    Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .map_err(fail)
}

pub fn build_runtime() -> Result<Runtime, TestCaseError> {
    Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .map_err(fail)
}
