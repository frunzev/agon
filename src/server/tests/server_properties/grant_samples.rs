use chrono::{DateTime, Utc};
use orchestration_api::accounts::DeviceRegistration;
use orchestration_core::device::{DeviceKind, DeviceRole, HardwareKeyKind};
use orchestration_core::device_grant::DeviceGrant;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::fixtures::{grant_for, identity_from_seed};

pub const STRANGER_SEED: u8 = 91;
pub const REFUSED_GRANT: &str = "the approval of the device does not verify";

#[derive(Clone, Copy, Debug)]
pub enum GrantFlaw {
    SignedByStranger,
    NamesStranger,
    ForAnotherName,
    ForAnotherRole,
    ForAnotherKind,
    ForAnotherKeyKind,
    ForAnotherSigningKey,
    ForAnotherSealingKey,
    ForAnotherMoment,
    ChangedSignature,
}

pub fn any_flaw() -> impl Strategy<Value = GrantFlaw> {
    prop_oneof![
        Just(GrantFlaw::SignedByStranger),
        Just(GrantFlaw::NamesStranger),
        Just(GrantFlaw::ForAnotherName),
        Just(GrantFlaw::ForAnotherRole),
        Just(GrantFlaw::ForAnotherKind),
        Just(GrantFlaw::ForAnotherKeyKind),
        Just(GrantFlaw::ForAnotherSigningKey),
        Just(GrantFlaw::ForAnotherSealingKey),
        Just(GrantFlaw::ForAnotherMoment),
        Just(GrantFlaw::ChangedSignature),
    ]
}

pub fn flawed_grant(
    flaw: GrantFlaw,
    approver: &DeviceIdentity,
    registration: &DeviceRegistration,
    granted_at: DateTime<Utc>,
) -> DeviceGrant {
    let stranger = identity_from_seed(STRANGER_SEED);
    let stranger_keys = stranger.public_identity();
    let mut other = registration.clone();
    match flaw {
        GrantFlaw::SignedByStranger => {
            return grant_for(&stranger, registration, granted_at);
        }
        GrantFlaw::NamesStranger => {
            return DeviceGrant {
                approver_signing_public_key: stranger_keys.signing_public_key,
                ..grant_for(approver, registration, granted_at)
            };
        }
        GrantFlaw::ForAnotherMoment => {
            return DeviceGrant {
                granted_at,
                ..grant_for(approver, registration, DateTime::<Utc>::MIN_UTC)
            };
        }
        GrantFlaw::ChangedSignature => {
            let mut grant = grant_for(approver, registration, granted_at);
            grant.signature[0] ^= 1;
            return grant;
        }
        GrantFlaw::ForAnotherName => other.name.push('x'),
        GrantFlaw::ForAnotherRole => other.role = another_role(other.role),
        GrantFlaw::ForAnotherKind => other.kind = another_kind(other.kind),
        GrantFlaw::ForAnotherKeyKind => {
            other.key_kind = HardwareKeyKind::SecureEnclave;
        }
        GrantFlaw::ForAnotherSigningKey => {
            other.signing_public_key = stranger_keys.signing_public_key;
        }
        GrantFlaw::ForAnotherSealingKey => {
            other.sealing_public_key = stranger_keys.sealing_public_key;
        }
    }
    grant_for(approver, &other, granted_at)
}

fn another_role(role: DeviceRole) -> DeviceRole {
    if role == DeviceRole::Runner {
        return DeviceRole::ClientAndRunner;
    }
    DeviceRole::Runner
}

fn another_kind(kind: DeviceKind) -> DeviceKind {
    if kind == DeviceKind::Computer {
        return DeviceKind::Phone;
    }
    DeviceKind::Computer
}
