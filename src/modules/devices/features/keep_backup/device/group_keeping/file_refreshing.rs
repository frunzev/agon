use tokio::sync::mpsc::Receiver;

use super::keeper_loop::KeeperContext;
use crate::devices::features::keep_backup::copy_missing_files;
use crate::devices::shared::{
    FILES_NOT_COPIED_FAILURE, NodeError, ServerClient, log_failure,
};
use crate::tasks::{AttachedFileStorage, remove_old_attached_files};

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
