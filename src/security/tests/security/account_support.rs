use std::collections::BTreeMap;

use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::device_grant::GrantedDevice;
use orchestration_security::device_grants::sign_device_grant;
use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::trust_record::TrustRecord;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::{secret_strategy, short_text_strategy};

const FIRST_DEVICE: usize = 0;
const MOST_LATER_DEVICES: usize = 5;

#[derive(Debug)]
pub struct SampleDevice {
    pub identity: DeviceIdentity,
    pub device: Device,
}

#[derive(Clone, Debug)]
pub struct DeviceDraft {
    secret: Vec<u8>,
    name: String,
    role: DeviceRole,
    kind: DeviceKind,
    key_kind: HardwareKeyKind,
    approver: Index,
}

#[derive(Debug)]
pub struct SampleAccount {
    pub members: Vec<SampleDevice>,
}

pub fn any_role() -> impl Strategy<Value = DeviceRole> {
    prop_oneof![
        Just(DeviceRole::Client),
        Just(DeviceRole::Runner),
        Just(DeviceRole::ClientAndRunner),
    ]
}

pub fn any_kind() -> impl Strategy<Value = DeviceKind> {
    prop_oneof![Just(DeviceKind::Computer), Just(DeviceKind::Phone)]
}

pub fn any_key_kind() -> impl Strategy<Value = HardwareKeyKind> {
    prop_oneof![
        Just(HardwareKeyKind::SecureEnclave),
        Just(HardwareKeyKind::Tpm),
        Just(HardwareKeyKind::StrongBox),
        Just(HardwareKeyKind::Software),
    ]
}

pub fn any_draft() -> impl Strategy<Value = DeviceDraft> {
    (
        secret_strategy(),
        short_text_strategy(),
        any_role(),
        any_kind(),
        any_key_kind(),
        any::<Index>(),
    )
        .prop_map(|(secret, name, role, kind, key_kind, approver)| {
            DeviceDraft {
                secret,
                name,
                role,
                kind,
                key_kind,
                approver,
            }
        })
}

pub fn any_account() -> impl Strategy<Value = SampleAccount> {
    (any_draft(), vec(any_draft(), 1..=MOST_LATER_DEVICES))
        .prop_filter_map("every secret makes an identity", |(first, later)| {
            build_account(first, &later).ok()
        })
}

pub fn moment_of(step: usize) -> DateTime<Utc> {
    let steps = i64::try_from(step).unwrap_or(i64::MAX);
    DateTime::UNIX_EPOCH + TimeDelta::seconds(steps)
}

pub fn is_client(device: &Device) -> bool {
    device.role != DeviceRole::Runner
}

pub fn open_draft(draft: &DeviceDraft) -> Result<SampleDevice, SecurityError> {
    let identity = DeviceIdentity::from_secret_bytes(&draft.secret)?;
    let keys = identity.public_identity();
    let device = Device {
        id: keys.device_id,
        name: draft.name.clone(),
        role: draft.role,
        kind: draft.kind,
        key_kind: draft.key_kind,
        signing_public_key: keys.signing_public_key,
        sealing_public_key: keys.sealing_public_key,
        workspaces: Vec::new(),
        workspace_proofs: BTreeMap::new(),
        paired_at: DateTime::UNIX_EPOCH,
        approved_by: None,
        grant: None,
        last_seen: DateTime::UNIX_EPOCH,
        revoked: false,
        peer_address: None,
        machine_fingerprint: None,
    };
    Ok(SampleDevice { identity, device })
}

pub fn let_in(
    device: &mut Device,
    approver: &DeviceIdentity,
    granted_at: DateTime<Utc>,
) {
    let granted_device = GrantedDevice::from(&*device);
    let grant = sign_device_grant(approver, &granted_device, granted_at);
    device.grant = Some(grant);
}

fn build_account(
    first: DeviceDraft,
    later: &[DeviceDraft],
) -> Result<SampleAccount, SecurityError> {
    let first = DeviceDraft {
        role: DeviceRole::Client,
        ..first
    };
    let mut founder = open_draft(&first)?;
    let_in(&mut founder.device, &founder.identity, moment_of(0));

    let mut account = SampleAccount {
        members: vec![founder],
    };
    for draft in later {
        account.add(draft)?;
    }
    Ok(account)
}

impl SampleAccount {
    pub fn add(&mut self, draft: &DeviceDraft) -> Result<(), SecurityError> {
        let mut newcomer = open_draft(draft)?;
        let approver = self.pick_client(draft.approver);
        let granted_at = moment_of(self.members.len());
        let_in(&mut newcomer.device, &approver.identity, granted_at);
        self.members.push(newcomer);
        Ok(())
    }

    pub fn pick_client(&self, choice: Index) -> &SampleDevice {
        let mut clients = Vec::new();
        for member in &self.members {
            if is_client(&member.device) {
                clients.push(member);
            }
        }
        clients[choice.index(clients.len())]
    }

    pub fn founder(&self) -> &SampleDevice {
        &self.members[FIRST_DEVICE]
    }

    pub fn list_devices(&self) -> Vec<Device> {
        let mut devices = Vec::new();
        for member in &self.members {
            devices.push(member.device.clone());
        }
        devices
    }

    pub fn record_of_founder(&self) -> Result<TrustRecord, SecurityError> {
        TrustRecord::begin_with(&self.founder().device)
    }
}
