use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::DeviceId;
use orchestration_node::device_trust::renew_founder_grant;
use orchestration_node::node_error::NodeError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;

use crate::support::granted_devices::{
    any_role, client_role, describe_device, granted_after, let_in,
};
use crate::support::test_device::fail;

const EARLIER_CASES: u32 = 24;
const CLOCK_SPREAD: std::ops::Range<i64> = -100_000..100_000;

#[derive(Clone, Copy, Debug)]
enum ForeignKey {
    Identifier,
    Signing,
    Sealing,
}

fn any_foreign_key() -> impl Strategy<Value = ForeignKey> {
    prop_oneof![
        Just(ForeignKey::Identifier),
        Just(ForeignKey::Signing),
        Just(ForeignKey::Sealing),
    ]
}

fn must_pair_again(outcome: &Result<Device, NodeError>) -> bool {
    matches!(outcome, Err(NodeError::NotLetIn))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EARLIER_CASES))]

    #[test]
    fn test_renew_founder_grant_property_the_founder_trusts_itself_again(
        role in client_role(),
        name in "[a-z]{1,12}",
        clock in CLOCK_SPREAD,
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let saved = Device { name, ..describe_device(&founder, role) };

        let renewed =
            renew_founder_grant(&founder, &saved, granted_after(clock))
                .map_err(fail)?;
        let record = TrustRecord::begin_with(&renewed).map_err(fail)?;

        prop_assert!(record.is_trusted_client(&founder.device_id()));
        prop_assert_eq!(Device { grant: None, ..renewed }, saved);
    }

    #[test]
    fn test_renew_founder_grant_property_a_joined_device_pairs_again(
        role in any_role(),
        approver in "[0-9a-f]{32}",
    ) {
        let member = DeviceIdentity::generate().map_err(fail)?;
        let saved = Device {
            approved_by: Some(DeviceId(approver)),
            ..describe_device(&member, role)
        };

        let outcome = renew_founder_grant(&member, &saved, granted_after(1));

        prop_assert!(must_pair_again(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_renew_founder_grant_property_runners_and_removed_never_begin(
        role in any_role(),
        revoked in any::<bool>(),
    ) {
        prop_assume!(revoked || role == DeviceRole::Runner);
        let device = DeviceIdentity::generate().map_err(fail)?;
        let saved = Device { revoked, ..describe_device(&device, role) };

        let outcome = renew_founder_grant(&device, &saved, granted_after(1));

        prop_assert!(must_pair_again(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_renew_founder_grant_property_foreign_keys_are_never_granted(
        role in client_role(),
        foreign_key in any_foreign_key(),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let foreign = describe_device(&stranger, role);
        let own = describe_device(&founder, role);
        let saved = match foreign_key {
            ForeignKey::Identifier => Device { id: foreign.id, ..own },
            ForeignKey::Signing => Device {
                signing_public_key: foreign.signing_public_key,
                ..own
            },
            ForeignKey::Sealing => Device {
                sealing_public_key: foreign.sealing_public_key,
                ..own
            },
        };

        let outcome = renew_founder_grant(&founder, &saved, granted_after(1));

        prop_assert!(must_pair_again(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_renew_founder_grant_property_a_retry_is_newer_than_the_last_try(
        role in client_role(),
        clocks in (CLOCK_SPREAD, CLOCK_SPREAD),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let saved = let_in(
            describe_device(&founder, role), &founder, granted_after(clocks.0),
        );

        let renewed =
            renew_founder_grant(&founder, &saved, granted_after(clocks.1))
                .map_err(fail)?;

        let earlier = saved.grant.map(|grant| grant.granted_at);
        let later = renewed.grant.map(|grant| grant.granted_at);
        prop_assert!(later > earlier);
    }
}
