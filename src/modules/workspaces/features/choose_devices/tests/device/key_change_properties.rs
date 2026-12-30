use std::collections::BTreeSet;

use agon_modules::workspaces::{
    ChangeWorkspaceKeyRequest, RequestMethod, WorkspaceKeyring,
    answer_key_requests, replace_every_key_without,
};
use agon_shared::encryption::{DeviceIdentity, WorkspaceKeyChain};
use agon_shared::ids::{DeviceId, WorkspaceId};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::made_up_device::{
    ListedDevice, MadeUpDesk, chain_at, describe_device, fail, hand_chain,
    new_identity, wait_for, workspace_number,
};

const MOST_CHANGES: usize = 3;
const CHANGE_ATTEMPTS: usize = 5;
const LONGEST_CHAIN_ON_REQUEST: usize = 512;
const CHANGED_MEANWHILE: u16 = 409;
const NOT_REPLACED: &str = "the device was taken out, but the workspace key \
    could not be changed yet, so it may still read new content; Agon tries \
    again by itself";

#[derive(Clone, Copy, Debug)]
#[allow(clippy::struct_excessive_bools)]
struct Neighbour {
    is_listed_member: bool,
    is_revoked: bool,
    is_let_in: bool,
    is_removed_here: bool,
    is_proof_honest: bool,
}

fn any_neighbour() -> impl Strategy<Value = Neighbour> {
    let often = || prop::bool::weighted(0.8);
    let rarely = || prop::bool::weighted(0.2);
    (often(), rarely(), often(), rarely(), often()).prop_map(
        |(listed, revoked, let_in, removed, honest)| Neighbour {
            is_listed_member: listed,
            is_revoked: revoked,
            is_let_in: let_in,
            is_removed_here: removed,
            is_proof_honest: honest,
        },
    )
}

fn list_neighbour(
    desk: &MadeUpDesk,
    neighbour: Neighbour,
    workspace_id: WorkspaceId,
    chain: &WorkspaceKeyChain,
) -> Result<DeviceIdentity, TestCaseError> {
    let identity = new_identity()?;
    let mut view = describe_device(&identity);
    view.is_revoked = neighbour.is_revoked;
    if neighbour.is_listed_member {
        view.workspaces.push(workspace_id);
    }
    let made_up = chain_at(0)?;
    let proving = if neighbour.is_proof_honest {
        chain
    } else {
        &made_up
    };
    let handed = hand_chain(&identity, &identity, workspace_id, proving)?;
    let proof = handed.membership_proof;
    view.workspace_proofs.insert(workspace_id, proof);
    desk.records().listed.push(ListedDevice {
        view,
        is_let_in: neighbour.is_let_in,
        is_removed_here: neighbour.is_removed_here,
    });
    Ok(identity)
}

fn read_changes(
    desk: &MadeUpDesk,
) -> Result<Vec<ChangeWorkspaceKeyRequest>, TestCaseError> {
    let mut changes = Vec::new();
    for request in &desk.records().requests {
        if request.method == RequestMethod::Put {
            changes.push(serde_json::from_slice(&request.body).map_err(fail)?);
        }
    }
    Ok(changes)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn test_replace_key_property_only_proven_members_get_the_next_key(
        generation in 0..=MOST_CHANGES,
        neighbours in vec(any_neighbour(), 1..6),
        departed in any::<Index>(),
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, generation)])?;
        desk.records().saved.needing_new_key.push(id);
        let before = desk.open_keyring().map_err(fail)?;
        let known = before.chain_for(id).map_err(fail)?;
        let mut devices = Vec::new();
        for neighbour in &neighbours {
            devices.push(list_neighbour(&desk, *neighbour, id, known)?);
        }
        let departed_place = departed.index(devices.len());
        let departed_id = devices[departed_place].device_id();

        wait_for(replace_every_key_without(&desk, [id], &departed_id))?
            .map_err(fail)?;

        let after = desk.open_keyring().map_err(fail)?;
        let next = after.chain_for(id).map_err(fail)?;
        prop_assert!(next.continues(known));
        prop_assert_eq!(next.generation(), known.generation() + 1);
        let changes = read_changes(&desk)?;
        prop_assert_eq!(changes.len(), 1);
        let change = &changes[0];
        prop_assert_eq!(change.expected_generation, known.generation());
        let paths = desk.list_requests();
        let expected_path = format!("/workspaces/{}/key", id.0);
        prop_assert_eq!(paths, vec![(RequestMethod::Put, expected_path)]);

        let mut staying = vec![desk.identity.device_id()];
        let mut left_out: Vec<DeviceId> = Vec::new();
        for (place, neighbour) in neighbours.iter().enumerate() {
            let device_id = devices[place].device_id();
            let is_listed =
                neighbour.is_listed_member && !neighbour.is_revoked;
            let is_staying = neighbour.is_let_in
                && !neighbour.is_removed_here
                && neighbour.is_proof_honest
                && place != departed_place;
            if is_listed && is_staying {
                staying.push(device_id);
            } else if is_listed {
                left_out.push(device_id);
            }
        }
        let recipients: Vec<DeviceId> =
            change.new_keys.iter().map(|key| key.device_id.clone()).collect();
        prop_assert_eq!(&recipients, &staying);
        prop_assert_eq!(&change.left_out, &left_out);
        for new_key in &change.new_keys {
            let handed = [new_key.sealed_workspace_key.clone()];
            let openers: Vec<&DeviceIdentity> = devices
                .iter()
                .chain([&*desk.identity])
                .filter(|device| {
                    WorkspaceKeyring::open_sealed_keys(device, &handed).is_ok()
                })
                .collect();
            prop_assert_eq!(openers.len(), 1);
            prop_assert_eq!(openers[0].device_id(), new_key.device_id.clone());
        }

        let records = desk.records();
        let own_key = &records.saved.sealed_keys[0];
        let own_proof = &records.saved.device.workspace_proofs[&id];
        prop_assert_eq!(own_proof, &own_key.membership_proof);
        prop_assert_eq!(records.trust.newest[&id], next.generation());
        prop_assert!(records.saved.needing_new_key.is_empty());
        prop_assert!(records.reports.is_empty());
    }

    #[test]
    fn test_replace_key_property_tries_again_only_after_a_change_meanwhile(
        refusals in 0_usize..8,
        last_status in prop_oneof![
            Just(CHANGED_MEANWHILE),
            400_u16..600,
        ],
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, 0)])?;
        let mut statuses = vec![CHANGED_MEANWHILE; refusals];
        statuses.push(last_status);
        desk.records().refusals.extend(statuses);
        let saved = desk.records().saved.clone();
        let stranger = new_identity()?.device_id();

        let change = replace_every_key_without(&desk, [id], &stranger);
        let outcome = wait_for(change)?;

        let conflicts =
            refusals + usize::from(last_status == CHANGED_MEANWHILE);
        let is_changed = last_status == CHANGED_MEANWHILE
            && conflicts < CHANGE_ATTEMPTS;
        let records = desk.records();
        let expected_requests = (conflicts + 1).min(CHANGE_ATTEMPTS);
        prop_assert_eq!(records.requests.len(), expected_requests);
        prop_assert_eq!(records.takeovers, conflicts.min(CHANGE_ATTEMPTS));
        prop_assert_eq!(outcome.is_ok(), is_changed);
        prop_assert_eq!(records.saved == saved, !is_changed);
        if let Err(problem) = outcome {
            prop_assert_eq!(problem.to_string(), NOT_REPLACED);
            let cause = if conflicts >= CHANGE_ATTEMPTS {
                NOT_REPLACED.to_owned()
            } else {
                format!("the app server answered {last_status}: refused")
            };
            prop_assert_eq!(&records.reports, &vec![cause]);
        }
    }

    #[test]
    fn test_replace_every_key_property_one_failure_stops_no_other_workspace(
        workspace_count in 1_usize..5,
        failing in any::<Index>(),
        has_failure in any::<bool>(),
    ) {
        let ids = Vec::from_iter((0..workspace_count).map(workspace_number));
        let held: Vec<_> = ids.iter().map(|id| (*id, 0)).collect();
        let desk = MadeUpDesk::holding(&held)?;
        let mut unknown = ids.clone();
        if has_failure {
            let place = failing.index(workspace_count);
            unknown.insert(place, workspace_number(99));
        }
        let stranger = new_identity()?.device_id();

        let outcome =
            wait_for(replace_every_key_without(&desk, unknown, &stranger))?;

        prop_assert_eq!(outcome.is_err(), has_failure);
        let keyring = desk.open_keyring().map_err(fail)?;
        for id in ids {
            let chain = keyring.chain_for(id).map_err(fail)?;
            prop_assert_eq!(chain.generation(), 1);
        }
    }

    #[test]
    fn test_answer_key_requests_property_a_client_changes_only_asked_keys(
        is_client in any::<bool>(),
        workspaces in vec(
            (
                any::<bool>(),
                LONGEST_CHAIN_ON_REQUEST - 2..=LONGEST_CHAIN_ON_REQUEST + 1,
            ),
            0..4,
        ),
    ) {
        let mut held = Vec::new();
        let mut asked = BTreeSet::new();
        for (number, (is_asked, generation)) in workspaces.iter().enumerate() {
            held.push((workspace_number(number), *generation));
            if *is_asked {
                asked.insert(workspace_number(number));
            }
        }
        let desk = MadeUpDesk::holding(&held)?;
        desk.records().saved.needing_new_key = asked.iter().copied().collect();
        desk.records().saved.device.is_client = is_client;
        let account = desk.records().saved.clone();

        wait_for(answer_key_requests(&desk, &account))?;

        let keyring = desk.open_keyring().map_err(fail)?;
        for (id, generation) in held {
            let is_changed = is_client
                && asked.contains(&id)
                && generation < LONGEST_CHAIN_ON_REQUEST;
            let expected = generation + usize::from(is_changed);
            let chain = keyring.chain_for(id).map_err(fail)?;
            prop_assert_eq!(chain.generation(), expected as u64);
        }
    }

    #[test]
    fn test_answer_key_requests_property_stops_when_another_device_was_faster(
        is_still_asked in any::<bool>(),
        other_status in 500_u16..600,
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, 0)])?;
        {
            let mut records = desk.records();
            records.saved.needing_new_key.push(id);
            records.is_asked_after_takeover = is_still_asked;
            records.refusals.extend([CHANGED_MEANWHILE, other_status]);
        }
        let account = desk.records().saved.clone();

        wait_for(answer_key_requests(&desk, &account))?;

        let records = desk.records();
        let expected = usize::from(is_still_asked);
        prop_assert_eq!(records.requests.len(), 1 + expected);
        prop_assert_eq!(records.reports.len(), expected);
        prop_assert_eq!(records.saved.sealed_keys[0].generation, 0);
    }
}
