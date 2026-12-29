use std::collections::BTreeSet;

use agon_modules::workspaces::AddWorkspaceDeviceRequest;
use agon_shared::ids::WorkspaceId;
use axum::http::StatusCode;
use chrono::TimeDelta;
use orchestration_api::routes::{SKILLS, TASKS};
use orchestration_core::device::DeviceRole;
use orchestration_security::machine_fingerprints::fingerprint_machine;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::deletion_fixtures::{read_last_audit_event, workspace_path};
use crate::device_place_fixtures::remove_from_workspace;
use crate::device_role_fixtures::pair_registration;
use crate::fixtures::{identity_from_seed, pair_device, registration_for};
use crate::placed_account::{
    FOUNDER, Memberships, PlacedAccount, any_memberships, open_placed_account,
};
use crate::removal_fixtures::revoke;
use crate::saved_state::{read_state, restart_after_change};
use crate::test_client::{TestServer, block_on};
use crate::workspace_key_fixtures::{
    change_for, change_key, key_of, list_marked, list_present_members,
    list_unread, read_account, read_generation, send_key_change,
};

const CASES: u32 = 12;
const LEAVER_SEED: u8 = 120;
const LATE_SEED: u8 = 121;
const MACHINE_NAME: &str = "made-up-machine";
const FIRST_GENERATION: u64 = 0;
const KEY_CHANGE_EVENT: &str = "Changed the key of workspace";
const CONTENT_ROUTES: [&str; 2] = [SKILLS, TASKS];

#[derive(Clone, Copy, Debug)]
enum Departure {
    Revoked,
    TakenOut,
    LeftByItself,
    PairedAgain,
}

fn any_departure() -> impl Strategy<Value = Departure> {
    prop_oneof![
        Just(Departure::Revoked),
        Just(Departure::TakenOut),
        Just(Departure::LeftByItself),
        Just(Departure::PairedAgain),
    ]
}

fn with_founder_everywhere(mut memberships: Memberships) -> Memberships {
    memberships[FOUNDER].fill(true);
    memberships
}

async fn let_leaver_go(
    test: &TestServer,
    placed: &PlacedAccount,
    departure: Departure,
) {
    let founder = &placed.devices[FOUNDER];
    let leaver = identity_from_seed(LEAVER_SEED);
    let leaver_id = leaver.device_id();
    let fingerprint = fingerprint_machine(MACHINE_NAME);
    let mut registration =
        registration_for(&leaver, "leaver", DeviceRole::Client);
    registration.machine_fingerprint = Some(fingerprint.clone());
    let paired = pair_registration(test, founder, &registration).await;
    assert!(paired.status.is_success(), "{paired:?}");

    match departure {
        Departure::Revoked => revoke(test, founder, LEAVER_SEED).await,
        Departure::TakenOut => {
            let workspace_id = founder.workspace_id;
            let removed =
                remove_from_workspace(test, founder, workspace_id, &leaver_id)
                    .await;
            assert_eq!(removed, StatusCode::NO_CONTENT);
        }
        Departure::LeftByItself => {
            let workspace = workspace_path(founder.workspace_id);
            let path = format!("{workspace}/devices/{}", leaver_id.0);
            let left = test.delete(&leaver, &path).await;
            assert_eq!(left.status, StatusCode::NO_CONTENT, "{left:?}");
        }
        Departure::PairedAgain => {
            test.clock.advance(TimeDelta::hours(1));
            let reinstalled = identity_from_seed(LATE_SEED);
            let mut registration =
                registration_for(&reinstalled, "leaver", DeviceRole::Client);
            registration.machine_fingerprint = Some(fingerprint);
            let paired = pair_registration(test, founder, &registration).await;
            assert!(paired.status.is_success(), "{paired:?}");
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_change_workspace_key_property_reaches_all_members_of_only_one(
        memberships in any_memberships().prop_map(with_founder_everywhere),
        chosen in any::<Index>(),
    ) {
        let test = TestServer::start();
        let (placed, chosen_id, last_event) = block_on(async {
            let placed = open_placed_account(&test, &memberships).await;
            let founder = &placed.devices[FOUNDER];
            let chosen_id = *chosen.get(&placed.workspace_ids);
            change_key(&test, founder, chosen_id, FIRST_GENERATION).await;
            let last_event = read_last_audit_event(&test, founder).await;
            (placed, chosen_id, last_event)
        });

        prop_assert!(last_event.starts_with(KEY_CHANGE_EVENT));
        for workspace_id in &placed.workspace_ids {
            let expected = u64::from(*workspace_id == chosen_id);
            for device_id in list_present_members(&test, *workspace_id) {
                let generation =
                    read_generation(&test, &device_id, *workspace_id);
                prop_assert_eq!(generation, Some(expected));
            }
        }
        let members: BTreeSet<_> =
            list_present_members(&test, chosen_id).into_iter().collect();
        prop_assert_eq!(list_unread(&test), members);
    }

    #[test]
    fn test_withdrawn_device_property_asks_for_new_keys_where_it_was(
        memberships in any_memberships().prop_map(with_founder_everywhere),
        departure in any_departure(),
    ) {
        let test = TestServer::start();
        let placed = block_on(open_placed_account(&test, &memberships));
        let test = restart_after_change(&test, |state| {
            let book = &mut state.workspace_book;
            let marked: Vec<_> = book.list_needing_new_key().collect();
            for workspace_id in marked {
                book.stop_asking_for_key(workspace_id);
            }
        });
        let (marked, shown, marked_after) = block_on(async {
            let_leaver_go(&test, &placed, departure).await;
            let marked = list_marked(&test);
            let mut shown = Vec::new();
            for device in &placed.devices {
                let account = read_account(&test, &device.owner).await;
                shown.push(account.workspaces_needing_new_key);
            }
            clear_marks(&test, &placed).await;
            let marked_after = list_marked(&test);
            (marked, shown, marked_after)
        });

        let left_id = placed.devices[FOUNDER].workspace_id;
        prop_assert_eq!(marked, BTreeSet::from([left_id]));
        for (shown_marks, places) in shown.iter().zip(&memberships) {
            let expected: Vec<WorkspaceId> =
                places[0].then_some(left_id).into_iter().collect();
            prop_assert_eq!(shown_marks, &expected);
        }
        prop_assert!(marked_after.is_empty());
    }

    #[test]
    fn test_refuse_unread_keys_property_content_waits_for_the_new_key(
        memberships in any_memberships().prop_map(with_founder_everywhere),
        chosen in any::<Index>(),
    ) {
        let test = TestServer::start();
        let statuses = block_on(async {
            let placed = open_placed_account(&test, &memberships).await;
            let founder = &placed.devices[FOUNDER];
            let chosen_place = chosen.index(placed.workspace_ids.len());
            let chosen_id = placed.workspace_ids[chosen_place];
            change_key(&test, founder, chosen_id, FIRST_GENERATION).await;
            let mut statuses = Vec::new();
            for (device, places) in placed.devices.iter().zip(&memberships) {
                for route in CONTENT_ROUTES {
                    let early = test.get(&device.owner, route).await.status;
                    statuses.push((early, places[chosen_place]));
                }
                read_account(&test, &device.owner).await;
                for route in CONTENT_ROUTES {
                    let later = test.get(&device.owner, route).await.status;
                    statuses.push((later, false));
                }
            }
            statuses
        });

        for (status, has_unread_key) in statuses {
            let expected = if has_unread_key {
                StatusCode::PRECONDITION_REQUIRED
            } else {
                StatusCode::OK
            };
            prop_assert_eq!(status, expected);
        }
    }

    #[test]
    fn test_add_workspace_device_property_only_with_the_current_key(
        generation in 0_u64..4,
        change_count in 0_u64..3,
    ) {
        let test = TestServer::start();
        let (status, stored) = block_on(async {
            let placed = open_placed_account(&test, &[vec![true]]).await;
            let founder = &placed.devices[FOUNDER];
            let workspace_id = founder.workspace_id;
            let late = identity_from_seed(LATE_SEED);
            let late_id = late.device_id();
            pair_device(&test, founder, &late, "late", DeviceRole::Client)
                .await;
            remove_from_workspace(&test, founder, workspace_id, &late_id)
                .await;
            for expected in 0..change_count {
                change_key(&test, founder, workspace_id, expected).await;
            }
            let request = AddWorkspaceDeviceRequest {
                device_id: late_id.clone(),
                sealed_workspace_key: key_of(workspace_id, generation),
            };
            let path = format!("{}/devices", workspace_path(workspace_id));
            let added = test.post(&founder.owner, &path, &request).await;
            let stored = read_generation(&test, &late_id, workspace_id);
            (added.status, stored)
        });

        if generation == change_count {
            prop_assert_eq!(status, StatusCode::OK);
            prop_assert_eq!(stored, Some(generation));
        } else {
            prop_assert_eq!(status, StatusCode::PRECONDITION_REQUIRED);
            prop_assert_eq!(stored, None);
        }
    }

    #[test]
    fn test_change_workspace_key_property_left_out_devices_keep_the_old_key(
        memberships in any_memberships().prop_map(with_founder_everywhere),
        is_left_out in any::<Index>(),
    ) {
        let test = TestServer::start();
        let (left_out, generations, unread) = block_on(async {
            let placed = open_placed_account(&test, &memberships).await;
            let founder = &placed.devices[FOUNDER];
            let founder_id = founder.owner.device_id();
            let workspace_id = founder.workspace_id;
            let members = list_present_members(&test, workspace_id);
            let chosen_id = is_left_out.get(&members).clone();
            let (mut left_out, mut recipients) = (Vec::new(), Vec::new());
            for member_id in &members {
                if *member_id == chosen_id && chosen_id != founder_id {
                    left_out.push(member_id.clone());
                } else {
                    recipients.push(member_id.clone());
                }
            }
            let mut change =
                change_for(workspace_id, FIRST_GENERATION, &recipients);
            change.left_out.clone_from(&left_out);
            let changed =
                send_key_change(&test, &founder.owner, workspace_id, &change)
                    .await;
            assert_eq!(changed.status, StatusCode::NO_CONTENT, "{changed:?}");
            let mut generations = Vec::new();
            for member_id in members {
                let generation =
                    read_generation(&test, &member_id, workspace_id);
                generations.push((member_id, generation));
            }
            (left_out, generations, list_unread(&test))
        });

        for (member_id, generation) in generations {
            let got_new_key = !left_out.contains(&member_id);
            prop_assert_eq!(generation, Some(u64::from(got_new_key)));
            prop_assert_eq!(unread.contains(&member_id), got_new_key);
        }
    }
}

async fn clear_marks(test: &TestServer, placed: &PlacedAccount) {
    let founder = &placed.devices[FOUNDER];
    for workspace_id in list_marked(test) {
        let founder_id = founder.owner.device_id();
        let generation = read_generation(test, &founder_id, workspace_id)
            .expect("the founder holds every workspace");
        change_key(test, founder, workspace_id, generation).await;
    }
}
