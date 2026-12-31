use agon_modules::devices::{Device, DeviceRole, TrustRecord};
use agon_shared::encryption::DeviceIdentity;
use proptest::prelude::*;

use super::signed_revocation_properties::revocation_by;
use crate::support::granted_devices::{
    begin_record, client_role, describe_device, granted_after, let_in,
};
use crate::support::property_failure::fail;

const APPROVER_CASES: u32 = 24;
const MOST_HELPERS: usize = 4;

#[derive(Debug)]
struct Household {
    laptop: DeviceIdentity,
    desktop: DeviceIdentity,
    mini: DeviceIdentity,
    known_to_mini: TrustRecord,
}

fn found_household() -> Result<Household, TestCaseError> {
    let laptop = new_identity()?;
    let desktop = new_identity()?;
    let mini = new_identity()?;
    let mut known_to_mini = begin_record(&laptop)?;
    known_to_mini.learn_grants(&[
        client_let_in(&desktop, &laptop),
        client_let_in(&mini, &laptop),
    ]);
    Ok(Household {
        laptop,
        desktop,
        mini,
        known_to_mini,
    })
}

fn new_identity() -> Result<DeviceIdentity, TestCaseError> {
    DeviceIdentity::generate().map_err(fail)
}

fn client_let_in(
    joined: &DeviceIdentity,
    approver: &DeviceIdentity,
) -> Device {
    let described = describe_device(joined, DeviceRole::Client);
    let_in(described, approver, granted_after(1))
}

fn invite_helpers(
    laptop: &DeviceIdentity,
    count: usize,
) -> Result<(Vec<DeviceIdentity>, Vec<Device>), TestCaseError> {
    let mut helpers: Vec<DeviceIdentity> = Vec::new();
    let mut listed = Vec::new();
    for _ in 0..count {
        let helper = new_identity()?;
        listed.push(client_let_in(&helper, helpers.last().unwrap_or(laptop)));
        helpers.push(helper);
    }
    Ok((helpers, listed))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(APPROVER_CASES))]

    #[test]
    fn test_learn_revocations_property_a_revoked_device_lets_nobody_in(
        helper_count in 1..=MOST_HELPERS,
        is_revoker_new in any::<bool>(),
        do_helpers_revoke_too in any::<bool>(),
        are_helpers_listed_first in any::<bool>(),
        are_helper_revocations_first in any::<bool>(),
    ) {
        let Household { laptop, desktop, mini, mut known_to_mini } =
            found_household()?;
        let (helpers, mut listed) = invite_helpers(&laptop, helper_count)?;
        let tablet = new_identity()?;
        listed.push(client_let_in(&tablet, &desktop));
        if !are_helpers_listed_first {
            listed.reverse();
        }
        let revoker = if is_revoker_new { &tablet } else { &desktop };
        let mut revocations =
            vec![revocation_by(revoker, &laptop.device_id())];
        if do_helpers_revoke_too {
            for helper in &helpers {
                revocations.push(revocation_by(helper, &laptop.device_id()));
                if !is_revoker_new {
                    let desktop_id = desktop.device_id();
                    revocations.push(revocation_by(helper, &desktop_id));
                }
            }
        }
        if are_helper_revocations_first {
            revocations.reverse();
        }

        known_to_mini.learn_revocations(
            &mini.device_id(),
            &listed,
            &revocations,
        );

        prop_assert!(known_to_mini.is_removed(&laptop.device_id()));
        prop_assert!(known_to_mini.is_trusted_client(&desktop.device_id()));
        prop_assert!(known_to_mini.is_trusted_client(&tablet.device_id()));
        for helper in &helpers {
            prop_assert!(
                !known_to_mini.is_trusted_client(&helper.device_id())
            );
        }
    }

    #[test]
    fn test_learn_revocations_property_a_new_device_may_revoke_its_approver(
        role in client_role(),
        is_listed_twice in any::<bool>(),
    ) {
        let Household { laptop, desktop, mini, mut known_to_mini } =
            found_household()?;
        let tablet = new_identity()?;
        let described = describe_device(&tablet, role);
        let mut listed = vec![let_in(described, &laptop, granted_after(2))];
        if is_listed_twice {
            listed.push(listed[0].clone());
        }
        let revocation = revocation_by(&tablet, &laptop.device_id());

        known_to_mini.learn_revocations(
            &mini.device_id(),
            &listed,
            &[revocation],
        );

        prop_assert!(known_to_mini.is_removed(&laptop.device_id()));
        prop_assert!(known_to_mini.is_trusted_client(&tablet.device_id()));
        prop_assert!(known_to_mini.is_trusted_client(&desktop.device_id()));
        prop_assert!(known_to_mini.is_trusted_client(&mini.device_id()));
    }

    #[test]
    fn test_learn_revocations_property_approvals_in_a_circle_come_to_an_end(
        is_first_newer in any::<bool>(),
    ) {
        let Household { laptop, desktop, mini, mut known_to_mini } =
            found_household()?;
        let (first, second) = (new_identity()?, new_identity()?);
        let describe = |joined: &DeviceIdentity| {
            describe_device(joined, DeviceRole::Client)
        };
        let later = if is_first_newer { (4, 3) } else { (3, 4) };
        let listed = [
            let_in(describe(&first), &laptop, granted_after(1)),
            let_in(describe(&second), &first, granted_after(later.1)),
            let_in(describe(&first), &second, granted_after(later.0)),
        ];
        let revocation = revocation_by(&second, &laptop.device_id());

        known_to_mini.learn_revocations(
            &mini.device_id(),
            &listed,
            &[revocation],
        );

        prop_assert!(known_to_mini.is_removed(&laptop.device_id()));
        prop_assert!(known_to_mini.is_trusted_client(&desktop.device_id()));
    }
}
