use std::collections::BTreeSet;

use orchestration_core::device::{
    Device, DeviceKind, DeviceRole, HardwareKeyKind,
};
use orchestration_core::device_grant::GrantedDevice;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::core_rules_properties::chat_workspace_properties::paired_device;

const KEY_LENGTHS: std::ops::Range<usize> = 0..64;
const ROLES: [DeviceRole; 3] = [
    DeviceRole::Client,
    DeviceRole::Runner,
    DeviceRole::ClientAndRunner,
];
const KINDS: [DeviceKind; 2] = [DeviceKind::Computer, DeviceKind::Phone];
const KEY_KINDS: [HardwareKeyKind; 4] = [
    HardwareKeyKind::SecureEnclave,
    HardwareKeyKind::Tpm,
    HardwareKeyKind::StrongBox,
    HardwareKeyKind::Software,
];

proptest! {
    #[test]
    fn test_granted_device_from_property_names_every_stored_fact(
        name in "\\PC{0,12}",
        role in select(ROLES.to_vec()),
        kind in select(KINDS.to_vec()),
        key_kind in select(KEY_KINDS.to_vec()),
        signing_public_key in vec(any::<u8>(), KEY_LENGTHS),
        sealing_public_key in vec(any::<u8>(), KEY_LENGTHS),
    ) {
        let device = Device {
            role,
            kind,
            key_kind,
            signing_public_key: signing_public_key.clone(),
            sealing_public_key: sealing_public_key.clone(),
            ..paired_device(&name, &BTreeSet::new())
        };

        let expected = GrantedDevice {
            name: &name,
            role,
            kind,
            key_kind,
            signing_public_key: &signing_public_key,
            sealing_public_key: &sealing_public_key,
        };
        prop_assert_eq!(GrantedDevice::from(&device), expected);
    }
}
