use std::fmt::Display;

use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::account_support::{
    any_account, any_draft, is_client, let_in, moment_of, open_draft,
};

fn fail(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

proptest! {
    #[test]
    fn test_find_client_key_property_every_trusted_client_has_its_own_key(
        account in any_account(),
    ) {
        let mut record = account.record_of_founder()?;
        record.keep_proven(account.list_devices());

        for member in &account.members {
            let key = member.device.signing_public_key.as_slice();
            let expected = is_client(&member.device).then_some(key);
            let found = record.find_client_key(&member.device.id);
            prop_assert_eq!(found, expected);
        }
    }

    #[test]
    fn test_find_client_key_property_a_removed_client_has_no_key(
        account in any_account(),
        choice in any::<Index>(),
    ) {
        let mut record = account.record_of_founder()?;
        record.keep_proven(account.list_devices());
        let removed = account.pick_client(choice);
        let was_known = record.find_client_key(&removed.device.id).is_some();

        record.remove(&removed.device.id);

        prop_assert!(was_known);
        prop_assert_eq!(record.find_client_key(&removed.device.id), None);
    }

    #[test]
    fn test_find_client_key_property_a_stranger_has_no_key(
        account in any_account(),
        draft in any_draft(),
        approves_itself in any::<bool>(),
    ) {
        let mut stranger = open_draft(&draft)?;
        if approves_itself {
            let_in(&mut stranger.device, &stranger.identity, moment_of(1));
        }
        let mut record = account.record_of_founder()?;
        let mut listed = account.list_devices();
        listed.push(stranger.device.clone());

        record.keep_proven(listed);

        prop_assert_eq!(record.find_client_key(&stranger.device.id), None);
        let founder = &account.founder().device;
        prop_assert!(record.find_client_key(&founder.id).is_some());
    }

    #[test]
    fn test_find_client_key_property_the_keys_survive_being_handed_on(
        account in any_account(),
    ) {
        let mut record = account.record_of_founder()?;
        record.keep_proven(account.list_devices());

        let written = serde_json::to_vec(&record).map_err(fail)?;
        let read: TrustRecord =
            serde_json::from_slice(&written).map_err(fail)?;

        for member in &account.members {
            let key = member.device.signing_public_key.as_slice();
            let expected = is_client(&member.device).then_some(key);
            prop_assert_eq!(read.find_client_key(&member.device.id), expected);
        }
    }
}
