use orchestration_api::server_group::ServerGroupView;
use orchestration_core::server_group::{ServerStanding, ServerTerm};

use super::hosting_logging::{BACKUP_CHOICE_FAILURE, log_failure};
use super::server_backup::copy_app_server;
use super::{HostedAppServer, forget_hosted_app_server};
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackupChoice {
    AlreadyFollowed,
    StartCopy,
    DeleteCopy,
}

pub(crate) async fn follow_backup_choice(
    node: &Node,
    session: &DeviceSession,
    seen_view: &ServerGroupView,
) {
    let following = async {
        let seen_choice = read_backup_choice(node, session, seen_view)?;
        if seen_choice == BackupChoice::AlreadyFollowed {
            return Ok(());
        }
        carry_out_latest_choice(node, session).await
    };
    log_failure(BACKUP_CHOICE_FAILURE, following.await);
}

async fn carry_out_latest_choice(
    node: &Node,
    session: &DeviceSession,
) -> Result<(), NodeError> {
    let _backup_change = node.lock_backup_changes().await;
    let latest_view = session.client().read_server_group().await?;
    match read_backup_choice(node, session, &latest_view)? {
        BackupChoice::AlreadyFollowed => Ok(()),
        BackupChoice::StartCopy => copy_app_server(node, session).await,
        BackupChoice::DeleteCopy => {
            forget_hosted_app_server(node).await?;
            node.reconnect_app_server()
        }
    }
}

fn read_backup_choice(
    node: &Node,
    session: &DeviceSession,
    view: &ServerGroupView,
) -> Result<BackupChoice, NodeError> {
    if view.standing != ServerStanding::Active {
        return Ok(BackupChoice::AlreadyFollowed);
    }
    let device_id = session.identity.device_id();
    let is_member = view.group.find_member_of_device(&device_id).is_some();
    let hosted_server = node
        .lock_hosted_app_server()
        .as_ref()
        .map(HostedAppServer::server);

    let Some(hosted_server) = hosted_server else {
        if view.requested_backups.contains(&device_id) {
            return Ok(BackupChoice::StartCopy);
        }
        return Ok(BackupChoice::AlreadyFollowed);
    };
    let own_view = hosted_server.describe_group()?;
    let is_backup = own_view.standing == ServerStanding::Backup;
    let is_current =
        is_as_recent(view.group.term.as_ref(), own_view.group.term.as_ref());
    if is_backup && !is_member && is_current {
        return Ok(BackupChoice::DeleteCopy);
    }
    Ok(BackupChoice::AlreadyFollowed)
}

fn is_as_recent(
    seen_term: Option<&ServerTerm>,
    own_term: Option<&ServerTerm>,
) -> bool {
    match (seen_term, own_term) {
        (Some(seen), Some(own)) => !own.outranks(seen),
        _ => false,
    }
}
