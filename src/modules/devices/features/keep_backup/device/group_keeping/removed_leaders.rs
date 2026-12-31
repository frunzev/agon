use super::keeper_loop::{KeeperContext, KeeperMemory};
use crate::devices::features::keep_backup::ProbeAnswer;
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

impl ProbeAnswer {
    pub(super) fn is_from_removed_leader(&self, record: &TrustRecord) -> bool {
        self.term
            .as_ref()
            .is_some_and(|term| record.is_removed(&term.claimed_by))
    }
}

pub(super) fn has_changed_since(
    context: &KeeperContext,
    view: &ServerGroupView,
) -> Result<bool, NodeError> {
    let current = describe_trusted_group(context)?;
    Ok(current.standing != view.standing
        || current.group.term != view.group.term)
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
