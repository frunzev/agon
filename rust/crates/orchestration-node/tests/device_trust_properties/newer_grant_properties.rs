use orchestration_core::device::Device;
use orchestration_node::device_trust::sign_newer_grant;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::support::granted_devices::{
    any_role, begin_record, client_role, describe_device, granted_after,
    let_in,
};
use crate::support::test_device::fail;

const GRANT_CASES: u32 = 24;
const CLOCK_SPREAD: std::ops::Range<i64> = -100_000..100_000;
const MOST_CHANGES: usize = 5;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GRANT_CASES))]

    #[test]
    fn test_sign_newer_grant_property_every_change_reaches_the_others(
        first_role in any_role(),
        changes in proptest::collection::vec(
            (any_role(), CLOCK_SPREAD), 1..MOST_CHANGES,
        ),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let member = DeviceIdentity::generate().map_err(fail)?;
        let mut record = begin_record(&founder)?;
        let mut device = let_in(
            describe_device(&member, first_role), &founder, granted_after(1),
        );
        record.keep_proven(vec![device.clone()]);

        for (role, clock) in changes {
            let changed = Device { role, ..device };
            let grant =
                sign_newer_grant(&founder, &changed, granted_after(clock));
            device = Device { grant: Some(grant), ..changed };

            let kept = record.keep_proven(vec![device.clone()]);

            prop_assert_eq!(kept, vec![device.clone()]);
        }
    }

    #[test]
    fn test_sign_newer_grant_property_an_earlier_role_never_comes_back(
        roles in (any_role(), any_role()),
        clock in CLOCK_SPREAD,
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let member = DeviceIdentity::generate().map_err(fail)?;
        let mut record = begin_record(&founder)?;
        let earlier = let_in(
            describe_device(&member, roles.0), &founder, granted_after(1),
        );
        let changed = Device { role: roles.1, ..earlier.clone() };
        let grant = sign_newer_grant(&founder, &changed, granted_after(clock));
        let later = Device { grant: Some(grant), ..changed };

        record.keep_proven(vec![earlier.clone()]);
        record.keep_proven(vec![later]);
        let kept = record.keep_proven(vec![earlier]);

        prop_assert_eq!(kept, Vec::<Device>::new());
    }

    #[test]
    fn test_sign_newer_grant_property_a_first_grant_counts_from_now(
        role in client_role(),
        clock in CLOCK_SPREAD,
    ) {
        let owner = DeviceIdentity::generate().map_err(fail)?;
        let device = describe_device(&owner, role);
        let now = granted_after(clock);

        let grant = sign_newer_grant(&owner, &device, now);

        prop_assert_eq!(grant.granted_at, now);
        prop_assert_eq!(
            grant.approver_signing_public_key,
            owner.public_identity().signing_public_key
        );
    }

    #[test]
    fn test_sign_newer_grant_property_a_steady_clock_is_used_as_it_is(
        role in any_role(),
        wait in 1_i64..100_000,
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let member = DeviceIdentity::generate().map_err(fail)?;
        let device = let_in(
            describe_device(&member, role), &founder, granted_after(0),
        );

        let grant = sign_newer_grant(&founder, &device, granted_after(wait));

        prop_assert_eq!(grant.granted_at, granted_after(wait));
    }
}
