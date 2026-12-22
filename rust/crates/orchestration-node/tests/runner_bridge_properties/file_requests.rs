use orchestration_node::live_link_messages::{FileRequest, RunnerMessage};
use proptest::test_runner::TestCaseError;

use crate::runner_bridge_properties::file_host_fixture::file_host;
use crate::runner_bridge_properties::file_host_steps::own_repository;
use crate::support::test_device::fail;

pub fn read_request(
    branch: &str,
    path: &str,
) -> Result<FileRequest, TestCaseError> {
    let host = file_host().map_err(fail)?;
    Ok(FileRequest::ReadFile {
        repository: own_repository(host).map_err(fail)?,
        branch: branch.to_owned(),
        path: path.to_owned(),
    })
}

pub fn refusal_reason(
    message: RunnerMessage,
) -> Result<String, TestCaseError> {
    match message {
        RunnerMessage::Refused { reason } => Ok(reason),
        other => Err(fail(format!("not refused: {other:?}"))),
    }
}
