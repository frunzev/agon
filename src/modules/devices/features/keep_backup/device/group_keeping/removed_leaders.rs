use super::keeper_loop::{KeeperContext, KeeperMemory};
use crate::devices::shared::{
    NodeError, ServerGroup, ServerGroupView, ServerTerm, TrustRecord,
};

impl KeeperMemory {
    pub(super) fn forget_removed_leaders(
        &mut self,
        group: &ServerGroup,
        record: &TrustRecord,
    ) {
        self.known_term
            .take_if(|term| record.is_removed(&term.claimed_by));
        self.followed.take_if(|leader| {
            group.find_member(leader).is_some_and(|member| {
                record.is_removed(&member.membership.device_id)
            })
        });
    }
}

pub(super) fn describe_group(
    context: &KeeperContext,
) -> Result<ServerGroupView, NodeError> {
    Ok(context.server.describe_group()?)
}

pub(super) fn describe_trusted_group(
    context: &KeeperContext,
) -> Result<ServerGroupView, NodeError> {
    let mut view = describe_group(context)?;
    let record = context.trusted_devices.read()?;
    let own_id = context.identity.device_id();
    let is_from_removed_leader = |term: &mut ServerTerm| {
        term.claimed_by != own_id && record.is_removed(&term.claimed_by)
    };
    view.group.term.take_if(is_from_removed_leader);
    Ok(view)
}
