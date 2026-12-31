use agon_modules::devices::{Device, sign_newer_grant};
use agon_shared::encryption::DeviceIdentity;
use chrono::{DateTime, Utc};
use proptest::prelude::*;

use crate::support::granted_devices::{
    any_role, begin_record, client_role, describe_device, granted_after,
    let_in,
};
use crate::support::property_failure::fail;

const GRANT_CASES: u32 = 24;
const CLOCK_SPREAD: std::ops::Range<i64> = -100_000..100_000;
const MOST_CHANGES: usize = 5;

fn any_moment() -> impl Strategy<Value = DateTime<Utc>> {
    let earliest = DateTime::<Utc>::MIN_UTC.timestamp();
    let latest = DateTime::<Utc>::MAX_UTC.timestamp();
    let moment = (earliest..=latest, 0_u32..1_000_000_000);
    prop_oneof![
        Just(DateTime::<Utc>::MIN_UTC),
        Just(DateTime::<Utc>::MAX_UTC),
        moment.prop_filter_map("a moment", |(seconds, nanoseconds)| {
            DateTime::from_timestamp(seconds, nanoseconds)
        }),
    ]
}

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
    fn test_sign_newer_grant_property_no_earlier_date_stops_a_change(
        role in any_role(),
        earlier in any_moment(),
        now in any_moment(),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let member = DeviceIdentity::generate().map_err(fail)?;
        let device = let_in(describe_device(&member, role), &founder, earlier);

        let grant = sign_newer_grant(&founder, &device, now);

        let is_newer = grant.granted_at > earlier;
        prop_assert!(is_newer || grant.granted_at == DateTime::<Utc>::MAX_UTC);
        prop_assert!(grant.granted_at >= now);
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
