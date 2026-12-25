use std::sync::Arc;

use chrono::Utc;
use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::identifiers::WorkspaceId;
use orchestration_p2p::peer_address::add_same_machine_addresses;
use orchestration_p2p::peer_configuration::RelayChoice;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::sign_peer_address;

use crate::fleet_text::describe;
use crate::link_endpoints::{bind_peer_endpoint, draw_endpoint_secret};

#[derive(Debug)]
pub struct PairedMachine {
    pub endpoint: Arc<PeerEndpoint>,
    pub device: Device,
}

pub async fn pair_machine(
    name: &str,
    role: DeviceRole,
    workspace_id: WorkspaceId,
) -> Result<PairedMachine, String> {
    let identity = DeviceIdentity::generate().map_err(describe)?;
    let endpoint_secret = draw_endpoint_secret()?;
    let endpoint =
        bind_peer_endpoint(endpoint_secret, RelayChoice::Disabled).await?;
    let address = add_same_machine_addresses(endpoint.peer_address());
    let paired_at = Utc::now();
    let signed_address = sign_peer_address(&identity, &address, paired_at);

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
        paired_at,
        approved_by: None,
        last_seen: paired_at,
        revoked: false,
        peer_address: Some(signed_address),
        machine_fingerprint: None,
    };
    Ok(PairedMachine {
        endpoint: Arc::new(endpoint),
        device,
    })
}
