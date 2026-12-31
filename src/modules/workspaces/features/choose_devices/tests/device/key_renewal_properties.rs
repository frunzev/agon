use agon_modules::workspaces::{
    AccountUpdates, AddWorkspaceDeviceRequest, WorkspaceKeyring,
    catch_up_server, renew_own_workspace_keys,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::made_up_device::{MadeUpDesk, fail, wait_for, workspace_number};

const MOST_CHANGES: usize = 3;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn test_catch_up_server_property_renews_only_what_the_server_lacks(
        workspaces in vec(
            (any::<bool>(), 0..=MOST_CHANGES, any::<bool>()), 0..5,
        ),
    ) {
        let mut held = Vec::new();
        for (number, (_, generation, _)) in workspaces.iter().enumerate() {
            held.push((workspace_number(number), *generation));
        }
        let desk = MadeUpDesk::holding(&held)?;
        let mut own_device = desk.records().saved.device.clone();
        let mut keys_there = desk.records().saved.sealed_keys.clone();
        let mut lacking = Vec::new();
        for (number, (is_known_there, _, is_from_another)) in
            workspaces.iter().enumerate()
        {
            let id = workspace_number(number);
            if !is_known_there {
                own_device.workspace_proofs.remove(&id);
            }
            if *is_from_another {
                keys_there[number].sender_signing_public_key[0] ^= 1;
            }
            if !is_known_there || *is_from_another {
                lacking.push(id);
            }
        }

        wait_for(catch_up_server(&desk, &own_device, &keys_there))?
            .map_err(fail)?;

        let keyring = desk.open_keyring().map_err(fail)?;
        let records = desk.records();
        prop_assert_eq!(records.requests.len(), lacking.len());
        for (request, id) in records.requests.iter().zip(lacking) {
            let expected_path = format!("/workspaces/{}/devices", id.0);
            prop_assert_eq!(&request.path, &expected_path);
            let sent: AddWorkspaceDeviceRequest =
                serde_json::from_slice(&request.body).map_err(fail)?;
            prop_assert_eq!(&sent.device_id, &desk.identity.device_id());
            let opened = WorkspaceKeyring::open_sealed_keys(
                &desk.identity, &[sent.sealed_workspace_key],
            ).map_err(fail)?;
            prop_assert_eq!(
                opened.chain_for(id).map_err(fail)?.to_bytes(),
                keyring.chain_for(id).map_err(fail)?.to_bytes()
            );
        }
    }

    #[test]
    fn test_renew_own_keys_property_a_workspace_without_a_key_is_skipped(
        held_count in 0_usize..4,
        asked_count in 0_usize..8,
    ) {
        let held = Vec::from_iter(
            (0..held_count).map(|number| (workspace_number(number), 0)),
        );
        let desk = MadeUpDesk::holding(&held)?;
        let asked = Vec::from_iter((0..asked_count).map(workspace_number));
        let session = desk.open_session().map_err(fail)?;

        wait_for(renew_own_workspace_keys(&session, &asked))?.map_err(fail)?;

        let sent = desk.records().requests.len();
        prop_assert_eq!(sent, held_count.min(asked_count));
    }
}
