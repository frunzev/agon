use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;

use crate::devices::shared::{
    HostedAppServer, Node, NodeError, ServerStanding, choose_term_after,
    sign_server_term,
};

pub(super) fn replace_app_server_on(
    node: &Node,
    identity: &DeviceIdentity,
    revoked_id: &DeviceId,
) -> Result<(), NodeError> {
    let kept_copy = node
        .lock_hosted_app_server()
        .as_ref()
        .map(HostedAppServer::server);
    let Some(server) = kept_copy else {
        return Ok(());
    };
    let view = server.describe_group()?;
    let is_backup_of_it = view.standing == ServerStanding::Backup
        && view.group.is_led_by(revoked_id);
    if !is_backup_of_it {
        return Ok(());
    }

    let known_term = node.device_files().load_highest_term()?;
    let seen_terms = [view.group.term_number(), known_term];
    let next_term = choose_term_after(&seen_terms, server.now());
    let term = sign_server_term(identity, next_term, server.device_id());
    node.shared_trusted_devices().change(|record| {
        server.replace_leader(&term, revoked_id)?;
        record.revoke_here(revoked_id);
        Ok(())
    })?;
    node.replace_removed_group(&server.describe_group()?.group)
}
