use std::slice::from_ref;

use agon_modules::devices::{
    AccountView, Device, DeviceRole, NodeError, accept_account,
};
use agon_modules::workspaces::SealedWorkspaceKey;
use agon_shared::encryption::{DeviceIdentity, encode_canonical_message};
use agon_shared::ids::WorkspaceId;
use proptest::prelude::*;

use crate::device::device_trust_properties::joined_account::{
    JoinedDevice, hand_new_key,
};
use crate::support::granted_devices::{
    any_role, client_role, describe_device, granted_after, let_in,
};
use crate::support::property_failure::fail;
use crate::support::sealing_properties::sealing_samples::workspace_number;

const ACCOUNT_CASES: u32 = 24;
const MOST_WORKSPACES: u128 = 4;
const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";

#[derive(Clone, Copy, Debug)]
enum KeyFlaw {
    FromStranger,
    FromRunner,
    FromRemovedClient,
    ForAnotherDevice,
    ForAnotherWorkspace,
    WithoutSignature,
    WithChangedKey,
    Unopenable,
}

fn any_key_flaw() -> impl Strategy<Value = KeyFlaw> {
    prop_oneof![
        Just(KeyFlaw::FromStranger),
        Just(KeyFlaw::FromRunner),
        Just(KeyFlaw::FromRemovedClient),
        Just(KeyFlaw::ForAnotherDevice),
        Just(KeyFlaw::ForAnotherWorkspace),
        Just(KeyFlaw::WithoutSignature),
        Just(KeyFlaw::WithChangedKey),
        Just(KeyFlaw::Unopenable),
    ]
}

fn build_flawed_key(
    joined: &JoinedDevice,
    flaw: KeyFlaw,
    workspace_id: WorkspaceId,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    let stranger = DeviceIdentity::generate().map_err(fail)?;
    let founder = &joined.founder;
    let own = &joined.identity;
    let honest = hand_new_key(founder, own, workspace_id)?;
    Ok(match flaw {
        KeyFlaw::FromStranger => hand_new_key(&stranger, own, workspace_id)?,
        KeyFlaw::FromRunner => {
            let (runner, _) = joined.admit(DeviceRole::Runner)?;
            hand_new_key(&runner, own, workspace_id)?
        }
        KeyFlaw::FromRemovedClient => {
            let (client, device) = joined.admit(DeviceRole::Client)?;
            let removed = Device {
                revoked: true,
                ..device
            };
            joined
                .trusted_devices
                .keep_proven(&joined.identity.device_id(), vec![removed])
                .map_err(fail)?;
            hand_new_key(&client, own, workspace_id)?
        }
        KeyFlaw::ForAnotherDevice => {
            hand_new_key(founder, &stranger, workspace_id)?
        }
        KeyFlaw::ForAnotherWorkspace => SealedWorkspaceKey {
            workspace_id,
            ..hand_new_key(founder, own, workspace_number(MOST_WORKSPACES))?
        },
        KeyFlaw::WithoutSignature => SealedWorkspaceKey {
            signature: Vec::new(),
            ..honest
        },
        KeyFlaw::WithChangedKey => SealedWorkspaceKey {
            sealed_key: hand_new_key(&stranger, own, workspace_id)?.sealed_key,
            ..honest
        },
        KeyFlaw::Unopenable => {
            let foreign = hand_new_key(founder, &stranger, workspace_id)?;
            let handover = encode_canonical_message(
                FIRST_KEY_DOMAIN,
                &[
                    workspace_id.0.as_bytes(),
                    &own.public_identity().sealing_public_key,
                    &foreign.sealed_key,
                ],
            );
            SealedWorkspaceKey {
                signature: founder.sign(&handover),
                ..foreign
            }
        }
    })
}

fn accept(
    joined: &JoinedDevice,
    known_keys: &[SealedWorkspaceKey],
    account: AccountView,
) -> Result<AccountView, NodeError> {
    accept_account(
        &joined.identity,
        &joined.trusted_devices,
        known_keys,
        account,
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ACCOUNT_CASES))]

    #[test]
    fn test_accept_account_property_keys_of_trusted_clients_are_kept(
        own_role in any_role(),
        sender_role in client_role(),
        workspace_count in 1..MOST_WORKSPACES,
    ) {
        let joined = JoinedDevice::join(own_role)?;
        let (sender, _) = joined.admit(sender_role)?;
        let mut handed = Vec::new();
        for number in 0..workspace_count {
            let workspace_id = workspace_number(number);
            let key = hand_new_key(&sender, &joined.identity, workspace_id)?;
            handed.push(key);
        }
        let account = joined.account_with(&handed);

        let accepted = accept(&joined, &[], account.clone()).map_err(fail)?;

        prop_assert_eq!(accepted, account);
    }

    #[test]
    fn test_accept_account_property_no_server_revokes_the_own_device(
        own_role in client_role(),
        was_told_before in any::<bool>(),
        lists_the_own_device in any::<bool>(),
    ) {
        let joined = JoinedDevice::join(own_role)?;
        let own_id = joined.identity.device_id();
        if was_told_before {
            joined.trusted_devices.remove(&own_id).map_err(fail)?;
        }
        let mut account = joined.account_with(&[]);
        account.device.revoked = true;

        if lists_the_own_device {
            let listed = vec![account.device.clone()];
            let learned = joined.trusted_devices.learn(&own_id, listed);
            prop_assert!(learned.map_err(fail)?.is_trusted_client(&own_id));
        }
        let accepted = accept(&joined, &[], account).map_err(fail)?;

        prop_assert_eq!(accepted, joined.account_with(&[]));
        let record = joined.trusted_devices.read().map_err(fail)?;
        prop_assert!(record.is_trusted_client(&own_id));
    }

    #[test]
    fn test_accept_account_property_other_keys_never_open_a_workspace(
        flaw in any_key_flaw(),
    ) {
        let joined = JoinedDevice::join(DeviceRole::ClientAndRunner)?;
        let honest_id = workspace_number(0);
        let flawed_id = workspace_number(1);
        let honest =
            hand_new_key(&joined.founder, &joined.identity, honest_id)?;
        let flawed = build_flawed_key(&joined, flaw, flawed_id)?;
        let account = joined.account_with(&[flawed, honest.clone()]);

        let accepted = accept(&joined, &[], account).map_err(fail)?;

        prop_assert_eq!(accepted, joined.account_with(&[honest]));
    }

    #[test]
    fn test_accept_account_property_another_first_key_replaces_no_known_one(
        is_honest_offer in any::<bool>(),
        flaw in any_key_flaw(),
    ) {
        let joined = JoinedDevice::join(DeviceRole::ClientAndRunner)?;
        let workspace_id = workspace_number(0);
        let known =
            hand_new_key(&joined.founder, &joined.identity, workspace_id)?;
        let offered = if is_honest_offer {
            hand_new_key(&joined.founder, &joined.identity, workspace_id)?
        } else {
            build_flawed_key(&joined, flaw, workspace_id)?
        };
        let account = joined.account_with(&[offered]);

        let accepted =
            accept(&joined, from_ref(&known), account).map_err(fail)?;

        prop_assert_eq!(accepted.sealed_workspace_keys, vec![known]);
    }

    #[test]
    fn test_accept_account_property_a_left_workspace_loses_its_key(
        kept_count in 0..MOST_WORKSPACES,
        left_count in 1..MOST_WORKSPACES,
    ) {
        let joined = JoinedDevice::join(DeviceRole::ClientAndRunner)?;
        let mut known_keys = Vec::new();
        for number in 0..kept_count + left_count {
            let workspace_id = workspace_number(number);
            known_keys.push(hand_new_key(
                &joined.founder, &joined.identity, workspace_id,
            )?);
        }
        let kept_length = usize::try_from(kept_count).map_err(fail)?;
        let kept_keys = &known_keys[..kept_length];

        let account = joined.account_with(kept_keys);
        let accepted =
            accept(&joined, &known_keys, account.clone()).map_err(fail)?;

        prop_assert_eq!(accepted, account);
    }

    #[test]
    fn test_accept_account_property_the_server_cannot_change_this_device(
        let_in_role in any_role(),
        claimed_role in any_role(),
        loses_its_grant in any::<bool>(),
    ) {
        prop_assume!(loses_its_grant || let_in_role != claimed_role);
        let joined = JoinedDevice::join(let_in_role)?;
        let mut account = joined.account_with(&[]);
        account.device.role = claimed_role;
        if loses_its_grant {
            account.device.grant = None;
        }

        let outcome = accept(&joined, &[], account);

        prop_assert!(
            matches!(outcome, Err(NodeError::NotLetIn)),
            "{:?}", outcome
        );
    }

    #[test]
    fn test_accept_account_property_an_account_of_another_is_refused(
        role in any_role(),
    ) {
        let joined = JoinedDevice::join(role)?;
        let other = DeviceIdentity::generate().map_err(fail)?;
        let mut account = joined.account_with(&[]);
        account.device = let_in(
            describe_device(&other, role), &joined.founder, granted_after(1),
        );

        let outcome = accept(&joined, &[], account);

        let is_refused =
            matches!(outcome, Err(NodeError::UnexpectedAnswer(_)));
        prop_assert!(is_refused, "{:?}", outcome);
    }
}
