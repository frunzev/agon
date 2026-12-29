use orchestration_core::peer_address::PeerAddress;
use orchestration_core::server_group::{
    AuditSigners, ServerGroup, ServerMember,
};
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::server_group::{
    ServerKeys, sign_server_membership, sign_server_term,
};

use super::granted_devices::granted_after;

pub fn sign_member(
    host: &DeviceIdentity,
    server: &DeviceIdentity,
    address: PeerAddress,
) -> ServerMember {
    let server_keys = ServerKeys {
        signing_public_key: server.public_identity().signing_public_key,
        endpoint_public_key: address.endpoint_public_key,
        door_public_key: address.door_public_key,
    };
    ServerMember {
        membership: sign_server_membership(
            host,
            &server_keys,
            granted_after(0),
        ),
        address,
    }
}

pub fn sign_group(
    active_host: &DeviceIdentity,
    active_member: ServerMember,
    term_number: u64,
) -> ServerGroup {
    let server_id = active_member.membership.server_id.clone();
    ServerGroup {
        term: Some(sign_server_term(active_host, term_number, server_id)),
        members: vec![active_member],
        audit_signers: AuditSigners::new(),
    }
}
