use agon_shared::ids::DeviceId;

use super::keeper_loop::{KeeperContext, KeeperMemory};
use super::keeper_signals::is_silence;
use crate::devices::features::keep_backup::{
    ReturnWorkRequest, SeparateWork, send_missing_files, split_into_batches,
};
use crate::devices::shared::{
    FILES_NOT_COPIED_FAILURE, NodeError, ServerClient, log_failure,
    log_keeper_problem,
};
use crate::tasks::AttachedFileStorage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ReturnedTerm {
    left_term: u64,
    has_left_behind: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum OwnWork {
    NothingToReturn,
    JustReturned,
}

pub(super) async fn return_own_work(
    context: &KeeperContext,
    memory: &mut KeeperMemory,
    replica_bytes: &[u8],
    leader: &DeviceId,
) -> Result<OwnWork, NodeError> {
    let server = &context.server;
    let Some(work) = server.find_separate_work(replica_bytes)? else {
        return Ok(OwnWork::NothingToReturn);
    };
    let left_term = work.left_term;
    let returned =
        memory.returned.filter(|known| known.left_term == left_term);
    let has_left_behind = match returned {
        Some(known) => known.has_left_behind,
        None if !work.has_known_start => true,
        None => {
            let client = memory.links.client_for(leader)?;
            match send_work(context, &client, work).await {
                Ok(has_left_behind) => {
                    memory.returned = Some(ReturnedTerm {
                        left_term,
                        has_left_behind,
                    });
                    return Ok(OwnWork::JustReturned);
                }
                Err(problem) if is_silence(&problem) => return Err(problem),
                Err(problem) => {
                    log_keeper_problem(&problem);
                    true
                }
            }
        }
    };
    if has_left_behind {
        server.keep_state_aside()?;
    }
    Ok(OwnWork::NothingToReturn)
}

async fn send_work(
    context: &KeeperContext,
    client: &ServerClient,
    work: SeparateWork,
) -> Result<bool, NodeError> {
    let leader = client.signed(&context.identity);
    let mut left_behind = work.set_aside;
    let mut batches = split_into_batches(work.entries).into_iter().peekable();
    while let Some(entries) = batches.next() {
        let is_last = batches.peek().is_none();
        let request = ReturnWorkRequest {
            left_term: work.left_term,
            entries,
            left_behind: if is_last { left_behind } else { 0 },
            is_last,
        };
        let answer = leader.return_work(&request).await?;
        left_behind = left_behind.saturating_add(answer.refused);
    }
    let server_directory = &context.server.settings().data_directory;
    let storage = AttachedFileStorage::new(server_directory);
    let sending = send_missing_files(&leader, &storage).await;
    log_failure(FILES_NOT_COPIED_FAILURE, sending);
    Ok(left_behind > 0)
}
