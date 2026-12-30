use agon_modules::devices::{
    DeviceRole, SignedRevocation, TrustRecord, approve_revocation,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::granted_devices::{
    any_role, begin_record, client_role, describe_device, granted_after,
    let_in,
};
use crate::support::property_failure::fail;

const REVOCATION_CASES: u32 = 24;
const MOST_DEVICES: usize = 5;

pub fn revocation_by(
    revoker: &DeviceIdentity,
    device_id: &DeviceId,
) -> SignedRevocation {
    let approval = approve_revocation(revoker, device_id);
    SignedRevocation {
        device_id: device_id.clone(),
        revoked_by: revoker.device_id(),
        approval_signature: approval.approval_signature,
    }
}

#[derive(Debug)]
struct Household {
    founder: DeviceIdentity,
    members: Vec<DeviceIdentity>,
    record: TrustRecord,
}

fn found_household(roles: &[DeviceRole]) -> Result<Household, TestCaseError> {
    let founder = DeviceIdentity::generate().map_err(fail)?;
    let mut record = begin_record(&founder)?;
    let mut members = Vec::new();
    for role in roles {
        let member = DeviceIdentity::generate().map_err(fail)?;
        let device = describe_device(&member, *role);
        record.learn_grants(&[let_in(device, &founder, granted_after(1))]);
        members.push(member);
    }
    Ok(Household {
        founder,
        members,
        record,
    })
}

fn stranger_id() -> Result<DeviceId, TestCaseError> {
    Ok(DeviceIdentity::generate().map_err(fail)?.device_id())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REVOCATION_CASES))]

    #[test]
    fn test_accept_revocations_property_only_a_client_can_revoke(
        roles in vec(any_role(), 2..MOST_DEVICES),
        revoker_index in any::<Index>(),
        target_index in any::<Index>(),
        was_revoker_removed in any::<bool>(),
    ) {
        let mut household = found_household(&roles)?;
        let revoker_position = revoker_index.index(roles.len());
        let revoker = &household.members[revoker_position];
        let target = household.members[target_index.index(roles.len())]
            .device_id();
        if was_revoker_removed {
            household.record.remove(&revoker.device_id());
        }
        let was_removed = household.record.is_removed(&target);
        let revocation = revocation_by(revoker, &target);

        household.record.accept_revocations(&stranger_id()?, &[revocation]);

        let is_allowed = !was_revoker_removed
            && roles[revoker_position] != DeviceRole::Runner;
        prop_assert_eq!(
            household.record.is_removed(&target),
            is_allowed || was_removed
        );
    }

    #[test]
    fn test_accept_revocations_property_a_forged_revocation_changes_nothing(
        roles in vec(client_role(), 2..MOST_DEVICES),
        flipped_byte in any::<Index>(),
        flipped_bit in 0..8_u32,
        names_another_target in any::<bool>(),
    ) {
        let mut household = found_household(&roles)?;
        let [target, other, ..] = household.members.as_slice() else {
            return Err(TestCaseError::reject("two members are needed"));
        };
        let mut forged =
            revocation_by(&household.founder, &target.device_id());
        if names_another_target {
            forged.device_id = other.device_id();
        } else {
            let length = forged.approval_signature.len();
            forged.approval_signature[flipped_byte.index(length)] ^=
                1 << flipped_bit;
        }
        let before = household.record.clone();

        household.record.accept_revocations(&stranger_id()?, &[forged]);

        prop_assert_eq!(household.record, before);
    }

    #[test]
    fn test_accept_revocations_property_a_stranger_revokes_nobody(
        roles in vec(client_role(), 1..MOST_DEVICES),
        target_index in any::<Index>(),
        pretends_to_be_the_founder in any::<bool>(),
    ) {
        let mut household = found_household(&roles)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let target =
            household.members[target_index.index(roles.len())].device_id();
        let mut revocation = revocation_by(&stranger, &target);
        if pretends_to_be_the_founder {
            revocation.revoked_by = household.founder.device_id();
        }
        let before = household.record.clone();

        household.record.accept_revocations(&stranger_id()?, &[revocation]);

        prop_assert_eq!(household.record, before);
    }

    #[test]
    fn test_accept_revocations_property_two_that_revoke_each_other_both_go(
        roles in vec(client_role(), 2..MOST_DEVICES),
        starts_with_the_second in any::<bool>(),
    ) {
        let mut household = found_household(&roles)?;
        let [first, second, ..] = household.members.as_slice() else {
            return Err(TestCaseError::reject("two members are needed"));
        };
        let (first_id, second_id) = (first.device_id(), second.device_id());
        let mut revocations = vec![
            revocation_by(first, &second_id),
            revocation_by(second, &first_id),
        ];
        if starts_with_the_second {
            revocations.reverse();
        }

        household
            .record
            .accept_revocations(&stranger_id()?, &revocations);

        prop_assert!(household.record.is_removed(&first_id));
        prop_assert!(household.record.is_removed(&second_id));
        prop_assert!(
            !household.record.is_removed(&household.founder.device_id())
        );
    }

    #[test]
    fn test_accept_revocations_property_the_own_device_stays(
        roles in vec(client_role(), 1..MOST_DEVICES),
        own_index in any::<Index>(),
    ) {
        let mut household = found_household(&roles)?;
        let own_id =
            household.members[own_index.index(roles.len())].device_id();
        let revocation = revocation_by(&household.founder, &own_id);

        household.record.accept_revocations(&own_id, &[revocation]);

        prop_assert!(!household.record.is_removed(&own_id));
    }

    #[test]
    fn test_learn_grants_property_an_unsigned_revocation_is_ignored(
        role in client_role(),
        is_listed_as_revoked in any::<bool>(),
    ) {
        let mut household = found_household(&[])?;
        let joining = DeviceIdentity::generate().map_err(fail)?;
        let mut listed = let_in(
            describe_device(&joining, role),
            &household.founder,
            granted_after(1),
        );
        listed.revoked = is_listed_as_revoked;

        household.record.learn_grants(&[listed]);

        prop_assert!(household.record.is_trusted_client(&joining.device_id()));
    }
}
