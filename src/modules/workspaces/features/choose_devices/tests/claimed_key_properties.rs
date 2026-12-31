use std::sync::Arc;

use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest,
    MOST_KEY_CHANGES_A_DAY, ask_for_new_keys,
};
use agon_shared::encryption::{DeviceIdentity, LONGEST_KEY_CHAIN};
use axum::http::{Method, StatusCode};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::made_up_account::{
    Account, MadeUpServer, Person, WORKSPACE_COUNT, identity_number,
    key_number, place_people, rewrite_book, workspace_number,
};

const PLACE: usize = 0;
const HONEST: usize = 0;
const FRIEND: usize = 1;
const HACKED: usize = 2;
const NEWCOMER: usize = 3;
const MOST_TRICKS: usize = 12;
const MOST_EARLIER_CHANGES: u64 = 6;

#[derive(Clone, Copy, Debug)]
enum Trick {
    RenewsItsOwnKey(u64),
    HandsAKeyTo(usize, u64),
    ChangesTheKey(u64),
}

#[derive(Clone, Copy, Debug)]
enum Departure {
    Revoked,
    TakenOut,
    NoLongerAClient,
}

fn any_key_number() -> impl Strategy<Value = u64> {
    prop_oneof![
        3 => 0..2 * MOST_KEY_CHANGES_A_DAY as u64,
        1 => 0..2 * LONGEST_KEY_CHAIN as u64,
        1 => Just(u64::MAX),
        1 => any::<u64>(),
    ]
}

fn any_trick() -> impl Strategy<Value = Trick> {
    prop_oneof![
        any_key_number().prop_map(Trick::RenewsItsOwnKey),
        (HONEST..=HACKED, any_key_number())
            .prop_map(|(holder, number)| Trick::HandsAKeyTo(holder, number)),
        any_key_number().prop_map(Trick::ChangesTheKey),
    ]
}

fn any_departure() -> impl Strategy<Value = Departure> {
    prop_oneof![
        Just(Departure::Revoked),
        Just(Departure::TakenOut),
        Just(Departure::NoLongerAClient),
    ]
}

fn start_shared_workspace(agreed: u64) -> Arc<MadeUpServer> {
    let member = Person {
        is_client: true,
        is_revoked: false,
        places: [true; WORKSPACE_COUNT],
    };
    let newcomer = Person {
        places: [false; WORKSPACE_COUNT],
        ..member.clone()
    };
    let people = [member.clone(), member.clone(), member, newcomer];
    let (mut account, identities) = place_people(&people);
    rewrite_book(&mut account.book, |saved| {
        for identity in &identities[HONEST..=HACKED] {
            let key = key_number(workspace_number(PLACE), agreed);
            saved.replace_key(&identity.device_id(), key);
        }
    });
    MadeUpServer::with(account)
}

fn hand_key(
    server: &Arc<MadeUpServer>,
    giver: &DeviceIdentity,
    holder: usize,
    number: u64,
) -> StatusCode {
    let workspace_id = workspace_number(PLACE);
    let request = AddWorkspaceDeviceRequest {
        device_id: identity_number(holder).device_id(),
        sealed_workspace_key: key_number(workspace_id, number),
    };
    let path = format!("/workspaces/{}/devices", workspace_id.0);
    server.ask(giver, &Method::POST, &path, &request).status
}

fn change_key(
    server: &Arc<MadeUpServer>,
    changer: &DeviceIdentity,
    expected_generation: u64,
) -> StatusCode {
    let workspace_id = workspace_number(PLACE);
    let next = expected_generation.wrapping_add(1);
    let account = server.account();
    let members = account
        .devices
        .values()
        .filter(|device| !device.is_revoked)
        .filter(|device| device.workspaces.contains(&workspace_id));
    let request = ChangeWorkspaceKeyRequest {
        expected_generation,
        new_keys: members
            .map(|device| AddWorkspaceDeviceRequest {
                device_id: device.id.clone(),
                sealed_workspace_key: key_number(workspace_id, next),
            })
            .collect(),
        left_out: Vec::new(),
    };
    let path = format!("/workspaces/{}/key", workspace_id.0);
    server.ask(changer, &Method::PUT, &path, &request).status
}

fn play(server: &Arc<MadeUpServer>, trick: Trick) -> StatusCode {
    let hacked = identity_number(HACKED);
    match trick {
        Trick::RenewsItsOwnKey(number) => {
            hand_key(server, &hacked, HACKED, number)
        }
        Trick::HandsAKeyTo(holder, number) => {
            hand_key(server, &hacked, holder, number)
        }
        Trick::ChangesTheKey(expected) => {
            change_key(server, &hacked, expected)
        }
    }
}

fn let_go(
    server: &Arc<MadeUpServer>,
    leaver: usize,
    departure: Departure,
) -> Arc<MadeUpServer> {
    let mut account: Account = server.account();
    let leaver_id = identity_number(leaver).device_id();
    let device = account.devices.get_mut(&leaver_id).expect("they exist");
    match departure {
        Departure::Revoked => device.is_revoked = true,
        Departure::TakenOut => device.workspaces.clear(),
        Departure::NoLongerAClient => device.is_client = false,
    }
    ask_for_new_keys(&mut account, &[workspace_number(PLACE)]);
    MadeUpServer::with(account)
}

fn stored_number(server: &Arc<MadeUpServer>, holder: usize) -> u64 {
    let account = server.account();
    let holder_id = identity_number(holder).device_id();
    let stored = account.book.find_key(&holder_id, workspace_number(PLACE));
    stored.expect("the device holds a key").generation
}

proptest! {
    #[test]
    fn test_change_key_property_who_is_gone_blocks_nobody(
        agreed in 0..MOST_EARLIER_CHANGES,
        tricks in vec(any_trick(), 0..MOST_TRICKS),
        departure in any_departure(),
        lets_a_newcomer_in in any::<bool>(),
    ) {
        let server = start_shared_workspace(agreed);
        for trick in tricks {
            play(&server, trick);
        }

        let server = let_go(&server, HACKED, departure);

        let honest = identity_number(HONEST);
        if lets_a_newcomer_in {
            let added = hand_key(&server, &honest, NEWCOMER, agreed);
            prop_assert_eq!(added, StatusCode::OK);
        }
        let changed = change_key(&server, &honest, agreed);
        prop_assert_eq!(changed, StatusCode::NO_CONTENT);
        prop_assert_eq!(stored_number(&server, HONEST), agreed + 1);
        let friend = identity_number(FRIEND);
        let changed_again = change_key(&server, &friend, agreed + 1);
        prop_assert_eq!(changed_again, StatusCode::NO_CONTENT);
    }

    #[test]
    fn test_add_device_property_a_device_puts_its_own_number_back(
        agreed in 0..MOST_EARLIER_CHANGES,
        tricks in vec(any_trick(), 0..MOST_TRICKS),
        departure in any_departure(),
    ) {
        let server = start_shared_workspace(agreed);
        for trick in tricks {
            play(&server, trick);
        }

        let server = let_go(&server, HACKED, departure);

        let honest = identity_number(HONEST);
        let renewed = hand_key(&server, &honest, HONEST, agreed);
        prop_assert_eq!(renewed, StatusCode::OK);
        prop_assert_eq!(stored_number(&server, HONEST), agreed);
    }

    #[test]
    fn test_put_confirmed_keys_back_property_each_member_gets_its_own_back(
        agreed in 0..MOST_EARLIER_CHANGES,
        tricks in vec(any_trick(), 0..MOST_TRICKS),
        departure in any_departure(),
        is_friend_a_runner in any::<bool>(),
    ) {
        let server = start_shared_workspace(agreed);
        let mut account = server.account();
        let friend_id = identity_number(FRIEND).device_id();
        let friend = account.devices.get_mut(&friend_id).expect("they exist");
        friend.is_client = !is_friend_a_runner;
        let server = MadeUpServer::with(account);
        for holder in [HONEST, FRIEND] {
            let own = identity_number(holder);
            let confirmed = hand_key(&server, &own, holder, agreed);
            prop_assert_eq!(confirmed, StatusCode::OK);
        }
        for trick in tricks {
            play(&server, trick);
        }

        let server = let_go(&server, HACKED, departure);

        for holder in [HONEST, FRIEND] {
            prop_assert_eq!(stored_number(&server, holder), agreed);
        }
    }

    #[test]
    fn test_count_key_changes_property_nobody_leaps_ahead_of_a_day(
        agreed in 0..MOST_EARLIER_CHANGES,
        tricks in vec(any_trick(), 0..MOST_TRICKS),
    ) {
        let server = start_shared_workspace(agreed);
        let furthest = agreed + MOST_KEY_CHANGES_A_DAY as u64;

        for trick in tricks {
            let before = server.account();
            let status = play(&server, trick);
            if !status.is_success() {
                prop_assert_eq!(server.account(), before);
            }
        }

        for holder in HONEST..=HACKED {
            prop_assert!(stored_number(&server, holder) <= furthest);
        }
    }

    #[test]
    fn test_confirmed_key_property_a_changer_that_left_is_still_followed(
        agreed in 0..MOST_EARLIER_CHANGES,
        departure in any_departure(),
        is_confirmed in any::<bool>(),
    ) {
        let server = start_shared_workspace(agreed);
        let changer = identity_number(HACKED);
        let friend = identity_number(FRIEND);
        let changed = change_key(&server, &changer, agreed);
        prop_assert_eq!(changed, StatusCode::NO_CONTENT);
        let records_before = server.records();
        if is_confirmed {
            let confirmed = hand_key(&server, &friend, FRIEND, agreed + 1);
            prop_assert_eq!(confirmed, StatusCode::OK);
        }
        prop_assert_eq!(server.records(), records_before);

        let server = let_go(&server, HACKED, departure);

        let behind = change_key(&server, &identity_number(HONEST), agreed);
        let expected = if is_confirmed {
            StatusCode::CONFLICT
        } else {
            StatusCode::NO_CONTENT
        };
        prop_assert_eq!(behind, expected);
        if is_confirmed {
            let followed = change_key(&server, &friend, agreed + 1);
            prop_assert_eq!(followed, StatusCode::NO_CONTENT);
        }
    }
}
