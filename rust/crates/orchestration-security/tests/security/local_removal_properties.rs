use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::account_support::{
    SampleAccount, any_account, any_draft, is_client, let_in, moment_of,
    open_draft,
};

const LATER: usize = 100;

fn remove_any_device(
    account: &SampleAccount,
    choice: Index,
) -> Result<(TrustRecord, DeviceId), TestCaseError> {
    let mut record = account.record_of_founder()?;
    record.keep_proven(account.list_devices());
    let position = choice.index(account.members.len());
    let removed_id = account.members[position].device.id.clone();
    record.remove(&removed_id);
    Ok((record, removed_id))
}

proptest! {
    #[test]
    fn test_remove_property_the_list_cannot_bring_a_device_back(
        account in any_account(),
        choice in any::<Index>(),
        later_looks in 1_usize..4,
    ) {
        let (mut record, removed_id) = remove_any_device(&account, choice)?;

        for _look in 0..later_looks {
            for kept in record.keep_proven(account.list_devices()) {
                prop_assert_eq!(kept.revoked, kept.id == removed_id);
            }
        }
        prop_assert!(record.is_removed(&removed_id));
        prop_assert!(!record.is_trusted_client(&removed_id));
    }

    #[test]
    fn test_remove_property_equals_hearing_of_it_from_the_list(
        account in any_account(),
        choice in any::<Index>(),
    ) {
        let position = choice.index(account.members.len());
        let mut devices = account.list_devices();
        devices[position].revoked = true;
        let mut told = account.record_of_founder()?;
        told.keep_proven(account.list_devices());
        let mut removing = told.clone();

        told.keep_proven(devices);
        removing.remove(&account.members[position].device.id);

        prop_assert_eq!(removing, told);
    }

    #[test]
    fn test_remove_property_the_removed_device_lets_nobody_in(
        account in any_account(),
        choice in any::<Index>(),
        draft in any_draft(),
    ) {
        let mut record = account.record_of_founder()?;
        record.keep_proven(account.list_devices());
        let removed = account.pick_client(choice);
        let mut newcomer = open_draft(&draft)?.device;
        let_in(&mut newcomer, &removed.identity, moment_of(LATER));

        record.remove(&removed.device.id);
        let kept = record.keep_proven(vec![newcomer]);

        prop_assert_eq!(kept, Vec::<Device>::new());
    }

    #[test]
    fn test_remove_property_every_other_client_stays_trusted(
        account in any_account(),
        choice in any::<Index>(),
    ) {
        let (record, removed_id) = remove_any_device(&account, choice)?;

        for member in &account.members {
            let stays = member.device.id != removed_id;
            prop_assert_eq!(
                record.is_trusted_client(&member.device.id),
                stays && is_client(&member.device),
            );
        }
    }
}
