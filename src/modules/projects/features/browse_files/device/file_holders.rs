use super::file_connect::ask_runner_for_files;
#[cfg(feature = "runner")]
use super::own_copy_reading::read_own_copy;
use crate::devices::{Device, DeviceSession, Node, NodeError};
use crate::tasks::{FileAnswer, FileRequest};

pub(super) async fn ask_holder_for_files(
    node: &Node,
    session: &DeviceSession,
    holder: &Device,
    request: FileRequest,
) -> Result<FileAnswer, NodeError> {
    if holder.id == session.account.device.id {
        let cache_root = node.device_files().repository_cache_directory();
        return read_own_copy(session, &cache_root, request).await;
    }
    ask_runner_for_files(node.peer_side()?, holder, request).await
}

#[cfg(not(feature = "runner"))]
fn read_own_copy(
    _session: &DeviceSession,
    _cache_root: &std::path::Path,
    _request: FileRequest,
) -> std::future::Ready<Result<FileAnswer, NodeError>> {
    std::future::ready(Err(NodeError::RunnerUnavailable))
}
