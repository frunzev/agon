use std::slice::from_ref;

use agon_modules::devices::{DeviceRole, accept_account};
use agon_modules::workspaces::SealedWorkspaceKey;
use agon_shared::encryption::{DeviceIdentity, WorkspaceKeyChain};
use proptest::prelude::*;

use crate::device::device_trust_properties::joined_account::{
    JoinedDevice, hand_chain,
};
use crate::support::granted_devices::any_role;
use crate::support::property_failure::fail;
use crate::support::sealing_properties::sealing_samples::{
    change_key_often, workspace_number,
};

const NEWER_KEY_CASES: u32 = 24;
const MOST_CHANGES: usize = 6;

#[derive(Clone, Copy, Debug)]
enum WrongSender {
    Stranger,
    Runner,
    RemovedClient,
}

fn any_wrong_sender() -> impl Strategy<Value = WrongSender> {
    prop_oneof![
        Just(WrongSender::Stranger),
        Just(WrongSender::Runner),
        Just(WrongSender::RemovedClient),
    ]
}

fn find_sender(
    joined: &JoinedDevice,
    wrong_sender: WrongSender,
) -> Result<DeviceIdentity, TestCaseError> {
    match wrong_sender {
        WrongSender::Stranger => DeviceIdentity::generate().map_err(fail),
        WrongSender::Runner => Ok(joined.admit(DeviceRole::Runner)?.0),
        WrongSender::RemovedClient => {
            let (client, device) = joined.admit(DeviceRole::Client)?;
            joined.trusted_devices.remove(&device.id).map_err(fail)?;
            Ok(client)
        }
    }
}

fn hand_from(
    joined: &JoinedDevice,
    sender: &DeviceIdentity,
    chain: &WorkspaceKeyChain,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    hand_chain(sender, &joined.identity, workspace_number(0), chain)
}

fn keep_after_offer(
    joined: &JoinedDevice,
    known: &[SealedWorkspaceKey],
    offered: &[SealedWorkspaceKey],
) -> Result<Vec<SealedWorkspaceKey>, TestCaseError> {
    let accepted = accept_account(
        &joined.identity,
        &joined.trusted_devices,
        known,
        joined.account_with(offered),
    );
    Ok(accepted.map_err(fail)?.sealed_workspace_keys)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NEWER_KEY_CASES))]

    #[test]
    fn test_accept_account_property_only_a_newer_key_replaces_the_known_one(
        role in any_role(),
        is_own_copy in any::<bool>(),
        known_generation in 0..=MOST_CHANGES,
        offered_generation in 0..=MOST_CHANGES,
    ) {
        let joined = JoinedDevice::join(role)?;
        let chains = change_key_often(MOST_CHANGES).map_err(fail)?;
        let founder = &joined.founder;
        let known = hand_from(&joined, founder, &chains[known_generation])?;
        let sender = if is_own_copy { &joined.identity } else { founder };
        let offered = hand_from(&joined, sender, &chains[offered_generation])?;

        let kept =
            keep_after_offer(&joined, from_ref(&known), from_ref(&offered))?;

        let is_newer = offered_generation > known_generation;
        prop_assert_eq!(kept, vec![if is_newer { offered } else { known }]);
    }

    #[test]
    fn test_accept_account_property_a_key_that_forgot_the_known_is_refused(
        known_generation in 0..=MOST_CHANGES,
        offered_generation in 0..=MOST_CHANGES,
    ) {
        let joined = JoinedDevice::join(DeviceRole::Client)?;
        let founder = &joined.founder;
        let known_chains = change_key_often(known_generation).map_err(fail)?;
        let made_up_chains =
            change_key_often(offered_generation).map_err(fail)?;
        let known =
            hand_from(&joined, founder, &known_chains[known_generation])?;
        let offered =
            hand_from(&joined, founder, &made_up_chains[offered_generation])?;

        let kept =
            keep_after_offer(&joined, from_ref(&known), from_ref(&offered))?;

        prop_assert_eq!(kept, vec![known]);
    }

    #[test]
    fn test_accept_account_property_a_newer_key_needs_a_trusted_client(
        wrong_sender in any_wrong_sender(),
        change_count in 1..=MOST_CHANGES,
    ) {
        let joined = JoinedDevice::join(DeviceRole::ClientAndRunner)?;
        let chains = change_key_often(change_count).map_err(fail)?;
        let known = hand_from(&joined, &joined.founder, &chains[0])?;
        let sender = find_sender(&joined, wrong_sender)?;
        let offered = hand_from(&joined, &sender, &chains[change_count])?;

        let kept =
            keep_after_offer(&joined, from_ref(&known), from_ref(&offered))?;

        prop_assert_eq!(kept, vec![known]);
    }

    #[test]
    fn test_accept_account_property_hiding_a_workspace_brings_no_old_key_back(
        role in any_role(),
        is_own_copy in any::<bool>(),
        known_generation in 0..=MOST_CHANGES,
        offered_generation in 0..=MOST_CHANGES,
    ) {
        let joined = JoinedDevice::join(role)?;
        let chains = change_key_often(MOST_CHANGES).map_err(fail)?;
        let founder = &joined.founder;
        let known = hand_from(&joined, founder, &chains[known_generation])?;
        let sender = if is_own_copy { &joined.identity } else { founder };
        let offered = hand_from(&joined, sender, &chains[offered_generation])?;

        let first = keep_after_offer(&joined, &[], from_ref(&known))?;
        let while_hidden = keep_after_offer(&joined, &first, &[])?;
        let shown_again =
            keep_after_offer(&joined, &while_hidden, from_ref(&offered))?;

        prop_assert_eq!(first, vec![known]);
        prop_assert!(while_hidden.is_empty());
        let is_old = offered_generation < known_generation;
        let expected = if is_old { vec![] } else { vec![offered] };
        prop_assert_eq!(shown_again, expected);
    }
}
