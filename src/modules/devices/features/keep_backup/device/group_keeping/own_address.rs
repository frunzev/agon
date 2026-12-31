use super::keeper_loop::KeeperContext;
use super::removed_leaders::describe_group;
use super::sign_own_member;
use crate::devices::shared::{NodeError, ServerGroupView, ServerMember};

pub(super) fn register_own_address(
    context: &KeeperContext,
) -> Result<(), NodeError> {
    let view = describe_group(context)?;
    let Some(member) = find_moved_member(context, &view) else {
        return Ok(());
    };
    context
        .server
        .register_member(&context.identity.device_id(), &member)?;
    Ok(())
}

pub(super) fn find_moved_member(
    context: &KeeperContext,
    view: &ServerGroupView,
) -> Option<ServerMember> {
    let own_member = view.group.find_member(&context.server.device_id())?;
    if own_member.address == context.endpoint.address() {
        return None;
    }
    let server_key = context.server.public_identity().signing_public_key;
    Some(sign_own_member(
        &context.identity,
        &context.endpoint,
        server_key,
        own_member.membership.joined_at,
    ))
}
