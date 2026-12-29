mod file_refreshing;
mod keeper_actions;
mod keeper_loop;
mod keeper_signals;
mod member_links;
mod own_turn;
mod takeover_asking;

use std::sync::Arc;

use chrono::{DateTime, Utc};
use orchestration_core::server_group::ServerMember;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::server_group::{
    ServerKeys, sign_server_membership, sign_server_term,
};

use super::HostedAppServer;
use super::hosted_endpoint::HostedEndpoint;
use crate::node::Node;
use crate::node_error::NodeError;
use keeper_loop::{KeeperContext, keep_group};
pub(crate) use own_turn::wait_for_own_turn;
pub(crate) use takeover_asking::TakeoverAsking;

const FOUNDING_TERM_NUMBER: u64 = 1;

pub(crate) fn keep_server_group(node: &Node) -> Result<(), NodeError> {
    let Some(identity) = node.find_identity()? else {
        return Ok(());
    };
    keep_hosted_group(node, identity)?;
    node.reconnect_app_server()
}

fn keep_hosted_group(
    node: &Node,
    identity: Arc<DeviceIdentity>,
) -> Result<(), NodeError> {
    let mut hosted_server = node.lock_hosted_app_server();
    let hosted = hosted_server.as_mut().ok_or(NodeError::NotKeepingServer)?;
    found_group_if_missing(hosted, &identity)?;
    let hosted_view = hosted.server().describe_group()?;
    node.device_files().save_server_group(&hosted_view.group)?;
    if hosted.is_keeping() {
        return Ok(());
    }
    let context = KeeperContext {
        server: hosted.server(),
        endpoint: hosted.endpoint(),
        identity,
        dialer: node.shared_server_dialer(),
        trusted_devices: node.shared_trusted_devices(),
        takeover_asking: hosted.takeover_asking(),
        leader_watch: hosted.leader_watch(),
        takeover_after: node.takeover_after(),
    };
    hosted.start_keeping(keep_group(context));
    Ok(())
}

pub(super) fn sign_own_member(
    identity: &DeviceIdentity,
    endpoint: &HostedEndpoint,
    server_signing_public_key: Vec<u8>,
    joined_at: DateTime<Utc>,
) -> ServerMember {
    let address = endpoint.address();
    let server_keys = ServerKeys {
        signing_public_key: server_signing_public_key,
        endpoint_public_key: address.endpoint_public_key,
        door_public_key: address.door_public_key,
    };
    ServerMember {
        membership: sign_server_membership(identity, &server_keys, joined_at),
        address,
    }
}

fn found_group_if_missing(
    hosted: &HostedAppServer,
    identity: &DeviceIdentity,
) -> Result<(), NodeError> {
    let server = hosted.server();
    let device_id = identity.device_id();
    let needs_founding = server.read(|state| {
        let has_group = state.server_group.term.is_some();
        Ok(!has_group && state.devices.contains_key(&device_id))
    });
    if !needs_founding? {
        return Ok(());
    }
    let server_key = server.public_identity().signing_public_key;
    let founder =
        sign_own_member(identity, &hosted.endpoint(), server_key, Utc::now());
    let term =
        sign_server_term(identity, FOUNDING_TERM_NUMBER, server.device_id());
    server.found_group(&founder, &term)?;
    Ok(())
}
