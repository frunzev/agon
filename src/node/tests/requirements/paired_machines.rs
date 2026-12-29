use std::collections::BTreeMap;

use chrono::Utc;
use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::identifiers::WorkspaceId;
use orchestration_node::link_point::LinkPoint;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::sign_peer_address;
use tokio::runtime::Handle;

use crate::fleet_text::describe;
use crate::link_endpoints::open_new_point;

#[derive(Debug)]
pub struct PairedMachine {
    pub link_point: LinkPoint,
    pub device: Device,
}

pub fn pair_machine(
    runtime: &Handle,
    name: &str,
    role: DeviceRole,
    workspace_id: WorkspaceId,
) -> Result<PairedMachine, String> {
    let identity = DeviceIdentity::generate().map_err(describe)?;
    let link_point = open_new_point(runtime)?;
    let paired_at = Utc::now();
    let signed_address =
        sign_peer_address(&identity, &link_point.address(), paired_at);

    let public = identity.public_identity();
    let device = Device {
        id: public.device_id,
        name: name.to_owned(),
        role,
        kind: DeviceKind::Computer,
        key_kind: HardwareKeyKind::Software,
        signing_public_key: public.signing_public_key,
        sealing_public_key: public.sealing_public_key,
        workspaces: vec![workspace_id],
        workspace_proofs: BTreeMap::new(),
        paired_at,
        approved_by: None,
        grant: None,
        last_seen: paired_at,
        revoked: false,
        peer_address: Some(signed_address),
        machine_fingerprint: None,
    };
    Ok(PairedMachine { link_point, device })
}
