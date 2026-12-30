use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;

use crate::devices::shared::{
    HostedAppServer, Node, NodeError, ServerStanding, sign_server_term,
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
    let next_term = view.group.term_number().max(known_term).saturating_add(1);
    let term = sign_server_term(identity, next_term, server.device_id());
    server.take_over(&term)?;
    node.remember_server_group(&server.describe_group()?.group)
}
