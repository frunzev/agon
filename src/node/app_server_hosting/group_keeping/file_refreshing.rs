use orchestration_server::{AttachedFileStorage, remove_old_attached_files};
use tokio::sync::mpsc::Receiver;

use super::keeper_loop::KeeperContext;
use crate::app_server_hosting::hosting_logging::{
    FILES_NOT_COPIED_FAILURE, log_failure,
};
use crate::attached_file_copying::copy_missing_files;
use crate::node_error::NodeError;
use crate::server_client::ServerClient;

pub(super) async fn refresh_files_from_leaders(
    context: &KeeperContext,
    mut reached_leaders: Receiver<ServerClient>,
) {
    while let Some(leader) = reached_leaders.recv().await {
        let refreshing = refresh_files(context, &leader).await;
        log_failure(FILES_NOT_COPIED_FAILURE, refreshing);
    }
}

async fn refresh_files(
    context: &KeeperContext,
    leader: &ServerClient,
) -> Result<(), NodeError> {
    remove_old_attached_files(&context.server)?;
    let server_directory = &context.server.settings().data_directory;
    let storage = AttachedFileStorage::new(server_directory);
    copy_missing_files(&leader.signed(&context.identity), &storage).await
}
