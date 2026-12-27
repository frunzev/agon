use std::collections::BTreeMap;

use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::device_grant::GrantedDevice;
use orchestration_security::device_grants::sign_device_grant;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;

use super::entity_strategies::sample_time;
use super::test_device::fail;

pub fn granted_after(steps: i64) -> DateTime<Utc> {
    sample_time() + TimeDelta::seconds(steps)
}

pub fn describe_device(identity: &DeviceIdentity, role: DeviceRole) -> Device {
    let public = identity.public_identity();
    Device {
        id: public.device_id,
        name: "laptop".to_owned(),
        role,
        kind: DeviceKind::Computer,
        key_kind: HardwareKeyKind::Software,
        signing_public_key: public.signing_public_key,
        sealing_public_key: public.sealing_public_key,
        workspaces: Vec::new(),
        workspace_proofs: BTreeMap::new(),
        paired_at: sample_time(),
        approved_by: None,
        grant: None,
        last_seen: sample_time(),
        revoked: false,
        peer_address: None,
        machine_fingerprint: None,
    }
}

pub fn let_in(
    device: Device,
    approver: &DeviceIdentity,
    granted_at: DateTime<Utc>,
) -> Device {
    let granted = GrantedDevice::from(&device);
    let grant = sign_device_grant(approver, &granted, granted_at);
    Device {
        grant: Some(grant),
        ..device
    }
}

pub fn describe_founder(founder: &DeviceIdentity) -> Device {
    let device = describe_device(founder, DeviceRole::ClientAndRunner);
    let_in(device, founder, granted_after(0))
}

pub fn begin_record(
    founder: &DeviceIdentity,
) -> Result<TrustRecord, TestCaseError> {
    TrustRecord::begin_with(&describe_founder(founder)).map_err(fail)
}

pub fn client_role() -> impl Strategy<Value = DeviceRole> {
    prop_oneof![Just(DeviceRole::Client), Just(DeviceRole::ClientAndRunner)]
}

pub fn any_role() -> impl Strategy<Value = DeviceRole> {
    prop_oneof![client_role(), Just(DeviceRole::Runner)]
}
