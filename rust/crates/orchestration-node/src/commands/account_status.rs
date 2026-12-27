use std::collections::BTreeSet;

use chrono::{DateTime, Utc};
use orchestration_api::server_group::ServerGroupView;
use orchestration_core::identifiers::DeviceId;
use serde::Serialize;

use super::account_commands::{AccountSummary, summarize_account};
#[cfg(feature = "app-server")]
use crate::app_server_hosting::{follow_backup_choice, wait_for_own_turn};
use crate::device_files::{DeviceFiles, PendingJoin, PendingJoinView};
use crate::hosting_problem::HostingProblemKind;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::peer_side::{AnnouncementState, PeerSide};
use crate::runner_settings::RunnerSettings;
#[cfg(not(feature = "app-server"))]
use crate::server_address::ServerAddress;
use crate::views::{
    AppServersView, describe_app_servers, describe_fresh_app_servers,
};

#[derive(Debug, Serialize)]
pub(super) struct ServerHealthView {
    reachable: bool,
    checked_at: DateTime<Utc>,
    problem: Option<String>,
    old_copy_saved_at: Option<DateTime<Utc>>,
    answering_devices: BTreeSet<DeviceId>,
}

#[derive(Debug, Serialize)]
pub(super) struct StatusView {
    server_address: Option<String>,
    server_reachable: bool,
    hosted_server_address: Option<String>,
    hosting_problem: Option<String>,
    hosting_problem_kind: Option<HostingProblemKind>,
    device_id: Option<DeviceId>,
    account: Option<AccountSummary>,
    pending_join: Option<PendingJoinView>,
    peer: Option<AnnouncementState>,
    runner_settings: Option<RunnerSettings>,
    runner_problem: Option<String>,
    app_servers: AppServersView,
    offline_devices: BTreeSet<DeviceId>,
    answering_devices: BTreeSet<DeviceId>,
}

pub(super) async fn check_server(node: &Node) -> ServerHealthView {
    let health = ask_app_server(node).await;
    #[cfg(feature = "app-server")]
    let old_copy_saved_at = node.find_waiting_copy();
    #[cfg(not(feature = "app-server"))]
    let old_copy_saved_at = None;
    ServerHealthView {
        reachable: health.is_ok(),
        checked_at: Utc::now(),
        problem: health.err().map(|error| error.to_string()),
        old_copy_saved_at,
        answering_devices: list_answering_devices(node),
    }
}

async fn ask_app_server(node: &Node) -> Result<(), NodeError> {
    #[cfg(feature = "app-server")]
    wait_for_own_turn(node).await?;
    node.app_server()?.check_health().await
}

fn list_answering_devices(node: &Node) -> BTreeSet<DeviceId> {
    let mut answering_devices = BTreeSet::new();
    if let Ok(peer_side) = node.peer_side() {
        answering_devices = peer_side.direct_answers.list_answering_devices();
    }
    if let Ok(Some(identity)) = node.find_identity() {
        answering_devices.insert(identity.device_id());
    }
    answering_devices
}

pub(super) async fn refresh_group_and_backup(
    node: &Node,
    session: &DeviceSession,
) -> Result<ServerGroupView, NodeError> {
    let fresh_view = node.refresh_server_group(session).await?;
    #[cfg(feature = "app-server")]
    follow_backup_choice(node, session, &fresh_view).await;
    Ok(fresh_view)
}

pub(super) async fn describe_status(
    node: &Node,
) -> Result<StatusView, NodeError> {
    let identity = node.find_identity()?;
    let is_server_reachable =
        node.hosting_problem().is_none() && check_server(node).await.reachable;
    let mut account =
        node.load_record_reporting_damage(DeviceFiles::load_account)?;

    let can_refresh_account = account.is_some() && is_server_reachable;
    let mut fresh_group_view = None;
    if can_refresh_account {
        let session = node.open_session()?;
        let fresh_account = node.refresh_saved_account(&session).await?;
        account = Some(fresh_account);
        fresh_group_view =
            Some(refresh_group_and_backup(node, &session).await?);
    }
    let own_device = account.as_ref().map(|known| &known.device);
    let app_servers = if let Some(fresh_view) = &fresh_group_view {
        describe_fresh_app_servers(fresh_view, own_device)
    } else {
        let stored_group =
            node.load_record_reporting_damage(DeviceFiles::load_server_group)?;
        describe_app_servers(stored_group.as_ref(), own_device)
    };

    let offline_devices = fresh_group_view
        .map(|view| view.offline_devices)
        .unwrap_or_default();

    let server_address = node
        .app_server()
        .ok()
        .map(|server| server.address().to_string());
    let pending_join =
        node.load_record_reporting_damage(DeviceFiles::load_pending_join)?;
    #[cfg(feature = "app-server")]
    let hosted_address = node.hosted_server_address();
    #[cfg(not(feature = "app-server"))]
    let hosted_address: Option<ServerAddress> = None;
    let hosting_problem = node.hosting_problem();
    let hosting_problem_kind =
        hosting_problem.as_ref().map(|problem| problem.kind);
    Ok(StatusView {
        server_address,
        server_reachable: is_server_reachable,
        hosted_server_address: hosted_address
            .map(|address| address.to_string()),
        hosting_problem: hosting_problem.map(|problem| problem.explanation),
        hosting_problem_kind,
        device_id: identity.map(|identity| identity.device_id()),
        account: account.as_ref().map(summarize_account),
        pending_join: pending_join.as_ref().map(PendingJoin::view),
        peer: node.peer_side().ok().map(PeerSide::announcement),
        runner_settings: node.runner_state().settings_in_effect(),
        runner_problem: node.runner_state().problem(),
        app_servers,
        offline_devices,
        answering_devices: list_answering_devices(node),
    })
}
