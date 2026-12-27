use orchestration_api::accounts::DeviceRegistration;
use orchestration_core::device::{Device, DeviceKind, HardwareKeyKind};
use orchestration_node::device_trust::require_asked_device;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::support::granted_devices::{any_role, describe_device};
use crate::support::test_device::fail;

const ASKED_CASES: u32 = 24;
const NAME_PATTERN: &str = "[a-z]{1,12}";

#[derive(Clone, Copy, Debug)]
enum Difference {
    Name,
    Role,
    Kind,
    KeyKind,
    SigningKey,
    SealingKey,
}

fn any_difference() -> impl Strategy<Value = Difference> {
    prop_oneof![
        Just(Difference::Name),
        Just(Difference::Role),
        Just(Difference::Kind),
        Just(Difference::KeyKind),
        Just(Difference::SigningKey),
        Just(Difference::SealingKey),
    ]
}

fn describe_asked(device: &Device) -> DeviceRegistration {
    DeviceRegistration {
        name: device.name.clone(),
        role: device.role,
        kind: device.kind,
        key_kind: device.key_kind,
        signing_public_key: device.signing_public_key.clone(),
        sealing_public_key: device.sealing_public_key.clone(),
        machine_fingerprint: None,
        peer_address: None,
    }
}

fn change_device(
    device: &Device,
    difference: Difference,
    other: &Device,
) -> Device {
    let mut changed = device.clone();
    match difference {
        Difference::Name => changed.name.push('x'),
        Difference::Role => changed.role = other.role,
        Difference::Kind => changed.kind = DeviceKind::Phone,
        Difference::KeyKind => {
            changed.key_kind = HardwareKeyKind::SecureEnclave;
        }
        Difference::SigningKey => {
            changed
                .signing_public_key
                .clone_from(&other.signing_public_key);
        }
        Difference::SealingKey => {
            changed
                .sealing_public_key
                .clone_from(&other.sealing_public_key);
        }
    }
    changed
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ASKED_CASES))]

    #[test]
    fn test_require_asked_device_property_the_same_device_is_taken(
        role in any_role(),
        name in NAME_PATTERN,
    ) {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let device = Device { name, ..describe_device(&identity, role) };
        let asked = describe_asked(&device);

        prop_assert!(require_asked_device(Some(&asked), &device).is_ok());
    }

    #[test]
    fn test_require_asked_device_property_any_difference_is_refused(
        roles in (any_role(), any_role()),
        difference in any_difference(),
    ) {
        prop_assume!(roles.0 != roles.1);
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let device = describe_device(&identity, roles.0);
        let other = describe_device(&stranger, roles.1);
        let asked = describe_asked(&device);

        let approved = change_device(&device, difference, &other);

        prop_assert!(require_asked_device(Some(&asked), &approved).is_err());
    }

    #[test]
    fn test_require_asked_device_property_nothing_asked_means_refused(
        role in any_role(),
        name in NAME_PATTERN,
    ) {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let device = Device { name, ..describe_device(&identity, role) };

        prop_assert!(require_asked_device(None, &device).is_err());
    }

    #[test]
    fn test_require_asked_device_property_another_device_is_refused(
        role in any_role(),
    ) {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let asked = describe_asked(&describe_device(&identity, role));
        let approved = describe_device(&stranger, role);

        prop_assert!(require_asked_device(Some(&asked), &approved).is_err());
    }
}
