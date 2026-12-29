use std::slice::from_ref;

use agon_shared::encryption::LONGEST_KEY_CHAIN;
use agon_shared::ids::{DeviceId, WorkspaceId};

use super::next_key::prepare_next_key;
use crate::workspaces::features::choose_devices::WORKSPACE_KEY;
use crate::workspaces::shared::{
    AccountServer, AccountUpdates, AccountWorkspaces,
    CHANGED_MEANWHILE_STATUS, DeviceProblem, KeySafe, KeyTrust, RequestMethod,
    SealedWorkspaceKey, ServerRequest, WorkspaceKeyProblem,
    name_workspace_path,
};

const CHANGE_ATTEMPTS: usize = 5;
const LONGEST_CHAIN_ON_REQUEST: u64 = LONGEST_KEY_CHAIN as u64 / 2;

pub async fn replace_every_key_without<Desk>(
    desk: &Desk,
    workspace_ids: impl IntoIterator<Item = WorkspaceId>,
    departed: &DeviceId,
) -> Result<(), DeviceProblem>
where
    Desk: AccountUpdates + KeySafe + KeyTrust,
{
    let mut key_changes = Ok(());
    for workspace_id in workspace_ids {
        let change = replace_key_without(desk, workspace_id, departed).await;
        key_changes = key_changes.and(change);
    }
    key_changes
}

pub async fn replace_key_without<Desk>(
    desk: &Desk,
    workspace_id: WorkspaceId,
    departed: &DeviceId,
) -> Result<(), DeviceProblem>
where
    Desk: AccountUpdates + KeySafe + KeyTrust,
{
    let _paused_updates = desk.pause_updates().await;
    let change = replace_workspace_key(desk, workspace_id, Some(departed));
    if let Err(problem) = change.await {
        desk.report_unchanged_key(&problem);
        return Err(WorkspaceKeyProblem::NotReplaced.into());
    }
    Ok(())
}

pub async fn answer_key_requests<Desk>(
    desk: &Desk,
    account: &AccountWorkspaces,
) where
    Desk: AccountUpdates + KeySafe + KeyTrust,
{
    if !account.device.is_client {
        return;
    }
    for held_key in &account.sealed_keys {
        let workspace_id = held_key.workspace_id;
        let is_asked = account.needing_new_key.contains(&workspace_id);
        if !is_asked || held_key.generation >= LONGEST_CHAIN_ON_REQUEST {
            continue;
        }
        let change = replace_workspace_key(desk, workspace_id, None);
        if let Err(problem) = change.await {
            desk.report_unchanged_key(&problem);
        }
    }
}

async fn replace_workspace_key<Desk>(
    desk: &Desk,
    workspace_id: WorkspaceId,
    departed: Option<&DeviceId>,
) -> Result<(), DeviceProblem>
where
    Desk: AccountUpdates + KeySafe + KeyTrust,
{
    let path = name_workspace_path(WORKSPACE_KEY, workspace_id);
    for _attempt in 0..CHANGE_ATTEMPTS {
        let session = desk.open_session()?;
        let next_key =
            prepare_next_key(&session, workspace_id, departed).await?;
        let request = ServerRequest::with_body(
            RequestMethod::Put,
            &path,
            &next_key.request,
        )?;
        match session.ask(request).await {
            Ok(_) => return keep_own_key(desk, next_key.own_key),
            Err(problem)
                if problem.is_rejected_with(CHANGED_MEANWHILE_STATUS) => {}
            Err(problem) => return Err(problem),
        }

        let account = desk.take_over_account(&session).await?;
        let is_still_asked = account.needing_new_key.contains(&workspace_id);
        if departed.is_none() && !is_still_asked {
            return Ok(());
        }
    }
    Err(WorkspaceKeyProblem::NotReplaced.into())
}

fn keep_own_key(
    desk: &(impl KeySafe + KeyTrust),
    own_key: SealedWorkspaceKey,
) -> Result<(), DeviceProblem> {
    desk.remember_keys(from_ref(&own_key))?;
    let mut account = desk.load_workspaces()?;
    let workspace_id = own_key.workspace_id;
    account
        .needing_new_key
        .retain(|needing| *needing != workspace_id);
    account
        .device
        .workspace_proofs
        .insert(workspace_id, own_key.membership_proof.clone());
    account
        .sealed_keys
        .retain(|held| held.workspace_id != workspace_id);
    account.sealed_keys.push(own_key);
    desk.save_workspaces(&account)
}
