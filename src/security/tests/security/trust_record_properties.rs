use orchestration_core::device::{Device, DeviceRole};
use orchestration_security::error::SecurityError;
use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::account_support::{
    DeviceDraft, SampleAccount, any_account, any_draft, any_role, is_client,
    let_in, moment_of, open_draft,
};
use crate::support::{flip_bit, short_text_strategy};

const LATER: usize = 100;

#[derive(Clone, Copy, Debug)]
enum Trick {
    NoGrant,
    OwnGrant,
    GrantOfAnother,
}

#[derive(Clone, Copy, Debug)]
enum Swap {
    SigningKey,
    SealingKey,
    Name,
    Role,
    Identifier,
}

fn any_trick() -> impl Strategy<Value = Trick> {
    prop_oneof![
        Just(Trick::NoGrant),
        Just(Trick::OwnGrant),
        Just(Trick::GrantOfAnother),
    ]
}

fn any_swap() -> impl Strategy<Value = Swap> {
    prop_oneof![
        Just(Swap::SigningKey),
        Just(Swap::SealingKey),
        Just(Swap::Name),
        Just(Swap::Role),
        Just(Swap::Identifier),
    ]
}

fn shuffled_account() -> impl Strategy<Value = (SampleAccount, Vec<Device>)> {
    any_account().prop_perturb(|account, mut random| {
        let mut devices = account.list_devices();
        for position in (1..devices.len()).rev() {
            let other = random.random_range(0..=position);
            devices.swap(position, other);
        }
        (account, devices)
    })
}

fn invent_device(
    account: &SampleAccount,
    draft: &DeviceDraft,
    trick: Trick,
    victim: Index,
) -> Result<Device, SecurityError> {
    let mut stranger = open_draft(draft)?;
    match trick {
        Trick::NoGrant => {}
        Trick::OwnGrant => {
            let_in(&mut stranger.device, &stranger.identity, moment_of(LATER));
        }
        Trick::GrantOfAnother => {
            let honest = victim.get(&account.members);
            stranger.device.grant.clone_from(&honest.device.grant);
        }
    }
    Ok(stranger.device)
}

fn swap_fact(
    device: &Device,
    stranger: &Device,
    swap: Swap,
    bit: u8,
) -> Device {
    let mut swapped = device.clone();
    match swap {
        Swap::SigningKey => {
            swapped
                .signing_public_key
                .clone_from(&stranger.signing_public_key);
        }
        Swap::SealingKey => {
            swapped.sealing_public_key =
                flip_bit(&device.sealing_public_key, 0, bit);
        }
        Swap::Name => swapped.name = format!("{} ", device.name),
        Swap::Role => swapped.role = another_role(device.role),
        Swap::Identifier => swapped.id = stranger.id.clone(),
    }
    swapped
}

fn another_role(role: DeviceRole) -> DeviceRole {
    match role {
        DeviceRole::Client => DeviceRole::ClientAndRunner,
        DeviceRole::ClientAndRunner => DeviceRole::Runner,
        DeviceRole::Runner => DeviceRole::Client,
    }
}

proptest! {
    #[test]
    fn test_begin_with_property_only_a_client_that_let_itself_in_begins(
        draft in any_draft(),
        other in any_draft(),
        signs_itself in any::<bool>(),
    ) {
        let mut first = open_draft(&draft)?;
        let another = open_draft(&other)?;
        let approver = if signs_itself {
            &first.identity
        } else {
            &another.identity
        };
        let_in(&mut first.device, approver, moment_of(0));

        let begun = TrustRecord::begin_with(&first.device);

        prop_assert_eq!(
            begun.is_ok(),
            signs_itself && is_client(&first.device),
        );
    }

    #[test]
    fn test_keep_proven_property_every_device_let_in_is_kept(
        (account, devices) in shuffled_account(),
    ) {
        let mut record = account.record_of_founder()?;

        let kept = record.keep_proven(devices.clone());

        prop_assert_eq!(kept, devices);
    }

    #[test]
    fn test_keep_proven_property_a_device_nobody_let_in_is_dropped(
        (account, mut devices) in shuffled_account(),
        draft in any_draft(),
        trick in any_trick(),
        victim in any::<Index>(),
        has_seen_the_others in any::<bool>(),
    ) {
        let mut record = account.record_of_founder()?;
        if has_seen_the_others {
            record.keep_proven(devices.clone());
        }
        let honest = devices.clone();
        devices.push(invent_device(&account, &draft, trick, victim)?);

        let kept = record.keep_proven(devices);

        prop_assert_eq!(kept, honest);
    }

    #[test]
    fn test_keep_proven_property_a_swapped_fact_is_never_kept(
        account in any_account(),
        draft in any_draft(),
        victim in any::<Index>(),
        swap in any_swap(),
        bit in any::<u8>(),
        has_seen_the_others in any::<bool>(),
    ) {
        let stranger = open_draft(&draft)?.device;
        let mut devices = account.list_devices();
        let mut record = account.record_of_founder()?;
        if has_seen_the_others {
            record.keep_proven(devices.clone());
        }
        let victim = victim.index(devices.len());
        let swapped = swap_fact(&devices[victim], &stranger, swap, bit);
        devices[victim] = swapped.clone();

        let kept = record.keep_proven(devices);

        prop_assert!(!kept.contains(&swapped));
    }

    #[test]
    fn test_keep_proven_property_only_a_client_changes_a_role(
        account in any_account(),
        changed in any::<Index>(),
        role in any_role(),
        signer in any::<Index>(),
    ) {
        let mut record = account.record_of_founder()?;
        let mut devices = account.list_devices();
        record.keep_proven(devices.clone());
        let changed = changed.index(devices.len());
        let signer = signer.get(&account.members);
        devices[changed].role = role;
        let_in(&mut devices[changed], &signer.identity, moment_of(LATER));

        let kept = record.keep_proven(devices.clone());

        prop_assert_eq!(
            kept.contains(&devices[changed]),
            is_client(&signer.device),
        );
        prop_assert!(kept.len() + 1 >= devices.len());
    }

    #[test]
    fn test_keep_proven_property_an_older_grant_does_not_come_back(
        account in any_account(),
        changed in any::<Index>(),
        role in any_role(),
        signer in any::<Index>(),
    ) {
        let mut record = account.record_of_founder()?;
        let earlier = account.list_devices();
        let mut later = earlier.clone();
        let changed = changed.index(later.len());
        let signer = account.pick_client(signer);
        later[changed].role = role;
        let_in(&mut later[changed], &signer.identity, moment_of(LATER));
        record.keep_proven(earlier.clone());
        let kept_later = record.keep_proven(later.clone());

        let kept_earlier = record.keep_proven(earlier.clone());

        prop_assert_eq!(&kept_later, &later);
        prop_assert!(!kept_earlier.contains(&earlier[changed]));
        prop_assert_eq!(record.keep_proven(later.clone()), later);
    }

    #[test]
    fn test_keep_proven_property_the_answer_survives_saving(
        (account, devices) in shuffled_account(),
        extra_name in short_text_strategy(),
    ) {
        let mut record = account.record_of_founder()?;
        record.keep_proven(devices.clone());
        let saved = serde_json::to_string(&record)?;

        let mut reopened: TrustRecord = serde_json::from_str(&saved)?;

        prop_assert_eq!(&reopened, &record);
        let mut renamed = devices.clone();
        renamed[0].name.push_str(&extra_name);
        prop_assert_eq!(
            reopened.keep_proven(renamed.clone()),
            record.keep_proven(renamed),
        );
        prop_assert_eq!(reopened.keep_proven(devices.clone()), devices);
    }
}
