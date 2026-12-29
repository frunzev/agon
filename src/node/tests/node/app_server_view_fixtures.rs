use std::collections::BTreeMap;

use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::server_group::ReplicaCopy;
use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::peer_address::{
    DOOR_PUBLIC_KEY_LENGTH, NO_COURIER, PeerAddress,
};
use orchestration_core::server_group::{
    AuditSigners, ServerGroup, ServerMember, ServerMembership, ServerTerm,
};

fn member_hosted_by(position: usize) -> ServerMember {
    let endpoint_public_key = [0; ENDPOINT_PUBLIC_KEY_LENGTH];
    let door_public_key = [0; DOOR_PUBLIC_KEY_LENGTH];
    let offset = i64::try_from(position).unwrap_or_default();
    ServerMember {
        membership: ServerMembership {
            device_id: DeviceId(format!("device-{position}")),
            server_id: DeviceId(format!("server-{position}")),
            server_signing_public_key: Vec::new(),
            endpoint_public_key,
            door_public_key,
            joined_at: DateTime::<Utc>::UNIX_EPOCH
                + TimeDelta::seconds(offset),
            signature: Vec::new(),
        },
        address: PeerAddress {
            endpoint_public_key,
            door_public_key,
            courier_public_key: NO_COURIER,
            direct_addresses: Vec::new(),
        },
    }
}

pub(crate) fn group_of(
    member_count: usize,
    active_position: usize,
) -> ServerGroup {
    let members: Vec<ServerMember> =
        (0..member_count).map(member_hosted_by).collect();
    let active = &members[active_position % member_count].membership;
    ServerGroup {
        term: Some(ServerTerm {
            number: 1,
            server_id: active.server_id.clone(),
            claimed_by: active.device_id.clone(),
            signature: Vec::new(),
        }),
        members,
        audit_signers: AuditSigners::new(),
    }
}

pub(crate) fn device_with(device_id: DeviceId, role: DeviceRole) -> Device {
    Device {
        id: device_id,
        name: "air-laptop".to_owned(),
        role,
        kind: DeviceKind::Computer,
        key_kind: HardwareKeyKind::Software,
        signing_public_key: Vec::new(),
        sealing_public_key: Vec::new(),
        workspaces: Vec::new(),
        workspace_proofs: BTreeMap::new(),
        paired_at: DateTime::<Utc>::UNIX_EPOCH,
        approved_by: None,
        grant: None,
        last_seen: DateTime::<Utc>::UNIX_EPOCH,
        revoked: false,
        peer_address: None,
        machine_fingerprint: None,
    }
}

pub(crate) fn copy_of(
    position: usize,
    verified_revision: u64,
    seconds: i64,
) -> ReplicaCopy {
    ReplicaCopy {
        device_id: DeviceId(format!("device-{position}")),
        verified_revision,
        verified_at: DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(seconds),
    }
}
