use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::account_support::{
    SampleAccount, any_account, any_draft, is_client, let_in, moment_of,
    open_draft,
};

const LATER: usize = 100;

#[derive(Debug)]
struct Removal {
    account: SampleAccount,
    removed: usize,
}

impl Removal {
    fn removed_id(&self) -> &DeviceId {
        &self.account.members[self.removed].device.id
    }

    fn list_after(&self) -> Vec<Device> {
        let mut devices = self.account.list_devices();
        devices[self.removed].revoked = true;
        devices
    }
}

fn any_removal() -> impl Strategy<Value = Removal> {
    (any_account(), any::<Index>()).prop_map(|(account, removed)| {
        let later_members = account.members.len() - 1;
        let removed = 1 + removed.index(later_members);
        Removal { account, removed }
    })
}

proptest! {
    #[test]
    fn test_keep_proven_property_a_removed_device_lets_nobody_in(
        removal in any_removal(),
        draft in any_draft(),
        has_seen_the_others in any::<bool>(),
        is_removal_hidden in any::<bool>(),
    ) {
        let mut record = removal.account.record_of_founder()?;
        if has_seen_the_others {
            record.keep_proven(removal.account.list_devices());
        }
        record.keep_proven(removal.list_after());
        let remover_signs = &removal.account.members[removal.removed];
        let mut newcomer = open_draft(&draft)?.device;
        let_in(&mut newcomer, &remover_signs.identity, moment_of(LATER));
        let mut devices = if is_removal_hidden {
            removal.account.list_devices()
        } else {
            removal.list_after()
        };
        devices.push(newcomer.clone());

        let kept = record.keep_proven(devices);

        prop_assert!(!kept.contains(&newcomer));
    }

    #[test]
    fn test_keep_proven_property_a_removal_is_never_forgotten(
        removal in any_removal(),
        later_looks in 1_usize..4,
    ) {
        let mut record = removal.account.record_of_founder()?;
        record.keep_proven(removal.account.list_devices());
        record.keep_proven(removal.list_after());

        for _look in 0..later_looks {
            let kept = record.keep_proven(removal.account.list_devices());

            prop_assert_eq!(kept, removal.list_after());
        }
        prop_assert!(!record.is_trusted_client(removal.removed_id()));
    }

    #[test]
    fn test_keep_proven_property_known_devices_outlive_their_approver(
        removal in any_removal(),
    ) {
        let mut record = removal.account.record_of_founder()?;
        record.keep_proven(removal.account.list_devices());

        let kept = record.keep_proven(removal.list_after());

        prop_assert_eq!(kept, removal.list_after());
    }

    #[test]
    fn test_keep_proven_property_a_renewed_grant_is_enough_for_newcomers(
        removal in any_removal(),
    ) {
        let mut devices = removal.list_after();
        let remover = removal.account.founder();
        for device in &mut devices {
            if device.id != remover.device.id {
                let_in(device, &remover.identity, moment_of(LATER));
            }
        }
        let mut record_of_newcomer = removal.account.record_of_founder()?;

        let kept = record_of_newcomer.keep_proven(devices.clone());

        prop_assert_eq!(kept, devices);
    }

    #[test]
    fn test_is_removed_property_every_removal_stays_known(
        removal in any_removal(),
        stranger in any_draft(),
        later_looks in 0_usize..3,
    ) {
        let mut record = removal.account.record_of_founder()?;
        let mut stranger = open_draft(&stranger)?.device;
        stranger.revoked = true;
        let mut devices = removal.list_after();
        devices.push(stranger.clone());
        record.keep_proven(devices);
        for _look in 0..later_looks {
            record.keep_proven(removal.account.list_devices());
        }

        prop_assert!(record.is_removed(&stranger.id));
        for member in &removal.account.members {
            let is_removed = &member.device.id == removal.removed_id();
            prop_assert_eq!(record.is_removed(&member.device.id), is_removed);
        }
    }

    #[test]
    fn test_is_trusted_client_property_only_proven_clients_are(
        account in any_account(),
        stranger in any_draft(),
    ) {
        let mut record = account.record_of_founder()?;
        let stranger = open_draft(&stranger)?.device;
        let mut devices = account.list_devices();
        devices.push(stranger.clone());

        record.keep_proven(devices);

        prop_assert!(!record.is_trusted_client(&stranger.id));
        for member in &account.members {
            prop_assert_eq!(
                record.is_trusted_client(&member.device.id),
                is_client(&member.device),
            );
        }
    }
}
