use agon_modules::devices::NodeError;
use proptest::prelude::*;

use crate::device::device_trust_properties::joined_account::JoinedDevice;
use crate::support::granted_devices::{any_role, client_role};
use crate::support::property_failure::fail;

const OWN_REMOVAL_CASES: u32 = 24;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OWN_REMOVAL_CASES))]

    #[test]
    fn test_learn_from_copy_property_no_copy_removes_the_own_device(
        own_role in client_role(),
        other_role in any_role(),
        was_told_before in any::<bool>(),
        names_the_own_device in any::<bool>(),
        names_another_device in any::<bool>(),
        is_accepted in any::<bool>(),
    ) {
        let joined = JoinedDevice::join(own_role)?;
        let own_id = joined.identity.device_id();
        let own_listing = vec![joined.account_with(&[]).device];
        let trusted_devices = &joined.trusted_devices;
        trusted_devices.keep_proven(&own_id, own_listing).map_err(fail)?;
        let (_, other) = joined.admit(other_role)?;
        if was_told_before {
            trusted_devices.remove(&own_id).map_err(fail)?;
        }

        let mut trusts_itself = false;
        let learned = trusted_devices.learn_from_copy(&own_id, |known| {
            trusts_itself = known.is_trusted_client(&own_id);
            let mut told = known.clone();
            if names_the_own_device {
                told.remove(&own_id);
            }
            if names_another_device {
                told.remove(&other.id);
            }
            if is_accepted { Ok(told) } else { Err(NodeError::NotLetIn) }
        });
        let record = trusted_devices.read().map_err(fail)?;

        prop_assert!(trusts_itself);
        prop_assert_eq!(learned.is_ok(), is_accepted);
        let is_unhealed = was_told_before && !is_accepted;
        prop_assert_eq!(record.is_removed(&own_id), is_unhealed);
        let is_removed = is_accepted && names_another_device;
        prop_assert_eq!(record.is_removed(&other.id), is_removed);
    }
}
