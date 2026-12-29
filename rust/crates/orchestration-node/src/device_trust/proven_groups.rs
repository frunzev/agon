use orchestration_core::server_group::{
    ServerGroup, ServerMember, ServerTerm,
};
use orchestration_security::server_group::{
    verify_server_membership, verify_server_term,
};
use orchestration_security::trust_record::TrustRecord;

use crate::node_error::NodeError;
use crate::server_group_check::check_server_group;

const UNPROVEN_TERM: &str = "its term is not signed by a trusted device";

pub fn keep_proven_group(
    record: &TrustRecord,
    group: ServerGroup,
) -> Result<ServerGroup, NodeError> {
    let mut proven_members = Vec::new();
    for member in group.members {
        if is_proven_member(record, &member) {
            proven_members.push(member);
        }
    }
    let proven_group = ServerGroup {
        members: proven_members,
        ..group
    };

    if let Some(term) = &proven_group.term
        && !is_proven_term(record, &proven_group, term)
    {
        return Err(NodeError::MalformedServerGroup(UNPROVEN_TERM));
    }
    check_server_group(&proven_group)?;
    Ok(proven_group)
}

fn is_proven_member(record: &TrustRecord, member: &ServerMember) -> bool {
    let membership = &member.membership;
    let device_key = record.find_client_key(&membership.device_id);
    device_key
        .is_some_and(|key| verify_server_membership(membership, key).is_ok())
}

fn is_proven_term(
    record: &TrustRecord,
    group: &ServerGroup,
    term: &ServerTerm,
) -> bool {
    let hosting_member = group.find_member(&term.server_id);
    let is_hosting_device = hosting_member
        .is_some_and(|member| member.membership.device_id == term.claimed_by);
    let device_key = record.find_client_key(&term.claimed_by);
    is_hosting_device
        && device_key.is_some_and(|key| verify_server_term(term, key).is_ok())
}
