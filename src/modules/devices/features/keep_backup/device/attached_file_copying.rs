use reqwest::StatusCode;

use crate::devices::shared::{NodeError, SignedServerClient, StoredFile};
use crate::tasks::AttachedFileStorage;

pub async fn copy_missing_files(
    leader: &SignedServerClient<'_>,
    storage: &AttachedFileStorage,
) -> Result<(), NodeError> {
    let listing = accept_not_found(leader.list_stored_files().await)?;
    let leader_files = listing.unwrap_or_default();
    let held_files = storage.list()?;
    for file in leader_files.difference(&held_files) {
        let answer = accept_not_found(leader.read_stored_file(file).await)?;
        let Some(sealed_contents) = answer else {
            continue;
        };
        check_size(file, &sealed_contents)?;
        storage.save(file.workspace_id, file.file_id, &sealed_contents)?;
    }
    Ok(())
}

pub async fn send_missing_files(
    leader: &SignedServerClient<'_>,
    storage: &AttachedFileStorage,
) -> Result<(), NodeError> {
    let leader_files = leader.list_stored_files().await?;
    let mut first_problem = None;
    for file in storage.list()?.difference(&leader_files) {
        let (workspace_id, file_id) = (file.workspace_id, file.file_id);
        let sealed_contents = storage.read(workspace_id, file_id)?;
        let sending = leader
            .save_attached_file(workspace_id, file_id, sealed_contents)
            .await;
        first_problem = first_problem.or(sending.err());
    }
    first_problem.map_or(Ok(()), Err)
}

fn accept_not_found<Answer>(
    answer: Result<Answer, NodeError>,
) -> Result<Option<Answer>, NodeError> {
    match answer {
        Err(problem) if problem.is_rejected_with(StatusCode::NOT_FOUND) => {
            Ok(None)
        }
        other_answer => other_answer.map(Some),
    }
}

fn check_size(
    file: &StoredFile,
    sealed_contents: &[u8],
) -> Result<(), NodeError> {
    let received_size = sealed_contents.len() as u64;
    if received_size != file.size {
        return Err(NodeError::UnexpectedAnswer(format!(
            "the file {} has {received_size} bytes instead of {}",
            file.file_id.0, file.size
        )));
    }
    Ok(())
}
