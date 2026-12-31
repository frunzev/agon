use std::mem;

use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::names::validate_name;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use agon_shared::refusals::Refusal;

use crate::workspaces::shared::{
    SealedWorkspaceKey, Workspace, WorkspaceProofs, WorkspaceState,
    find_member_workspace_mut, is_workspace_member, require_workspace_member,
};

const LAST_WORKSPACE_COUNT: usize = 1;

pub fn list_own_workspaces(
    state: &impl WorkspaceState,
    device_id: &DeviceId,
) -> Vec<Workspace> {
    state
        .workspace_book()
        .list()
        .filter(|workspace| {
            is_workspace_member(state, device_id, workspace.id)
        })
        .cloned()
        .collect()
}

pub fn require_new_workspace(
    state: &impl WorkspaceState,
    name: &str,
    workspace_id: WorkspaceId,
) -> Result<(), Refusal> {
    validate_name(name)?;
    if state.workspace_book().contains(workspace_id) {
        return Err(Refusal::Conflict(
            "the workspace already exists".to_owned(),
        ));
    }
    Ok(())
}

pub fn open_first_workspace(
    state: &mut impl WorkspaceState,
    founder_id: &DeviceId,
    name: &str,
    sealed_key: &SealedWorkspaceKey,
    proofs: &WorkspaceProofs,
    server_address: &str,
) -> Result<(), Refusal> {
    if state.workspace_book().list().next().is_some() {
        return Err(Refusal::Conflict(
            "the account already has a workspace".to_owned(),
        ));
    }
    let is_client = state
        .find_member(founder_id)
        .is_some_and(|founder| founder.is_client && !founder.is_revoked);
    if !is_client {
        return Err(Refusal::Forbidden(
            "only a client device opens the first workspace",
        ));
    }
    open_workspace(
        state,
        founder_id,
        name,
        sealed_key,
        proofs,
        server_address,
    )?;
    Ok(())
}

pub fn open_workspace(
    state: &mut impl WorkspaceState,
    creator_id: &DeviceId,
    name: &str,
    sealed_key: &SealedWorkspaceKey,
    proofs: &WorkspaceProofs,
    server_address: &str,
) -> Result<Change<Workspace>, Refusal> {
    let workspace_id = sealed_key.workspace_id;
    require_new_workspace(state, name, workspace_id)?;
    let workspace = Workspace {
        id: workspace_id,
        name: name.to_owned(),
        app_server_address: server_address.to_owned(),
        approval_policy: ApprovalPolicy::default(),
        protected_files: ProtectedFiles::default(),
        proofs: proofs.clone(),
    };
    let proof = &sealed_key.membership_proof;
    state.let_in(creator_id, workspace_id, proof)?;
    let book = state.workspace_book_mut();
    book.add(workspace.clone());
    book.store_key(creator_id, sealed_key, creator_id);
    Ok(record(workspace, format!("Created workspace {name}")))
}

pub fn rename_workspace(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
    name: &str,
) -> Result<Change<Workspace>, Refusal> {
    validate_name(name)?;
    let workspace = find_member_workspace_mut(state, caller_id, workspace_id)?;
    let earlier_name = mem::replace(&mut workspace.name, name.to_owned());
    Ok(record(
        workspace.clone(),
        format!("Renamed workspace {earlier_name} to {name}"),
    ))
}

pub fn delete_workspace(
    state: &mut impl WorkspaceState,
    caller_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Result<Change<()>, Refusal> {
    let book = state.workspace_book();
    let workspace = book
        .find(workspace_id)
        .ok_or(Refusal::NotFound("the workspace"))?
        .clone();
    let is_last = book.list().count() <= LAST_WORKSPACE_COUNT;
    require_workspace_member(state, caller_id, workspace_id)?;
    if is_last {
        return Err(Refusal::Conflict(
            "the last workspace cannot be deleted".to_owned(),
        ));
    }
    if state.has_running_task(workspace_id) {
        return Err(Refusal::Conflict(format!(
            "a task in workspace {} is running; cancel its run first",
            workspace.name
        )));
    }

    let member_ids: Vec<DeviceId> = state
        .list_members()
        .into_iter()
        .map(|member| member.id.clone())
        .collect();
    for member_id in member_ids {
        state.let_out(&member_id, workspace_id);
    }
    state.workspace_book_mut().remove(workspace_id);
    state.hear_workspace_deleted(workspace_id);
    Ok(record((), format!("Deleted workspace {}", workspace.name)))
}

fn record<Outcome>(outcome: Outcome, event_text: String) -> Change<Outcome> {
    Change::recorded(outcome, ChangeTopic::Workspaces, event_text)
}
