use std::thread;

use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::{Value, json};

use crate::support::changing_group::{
    CLIENT_ROLE, ChangingGroup, RUNNER_ROLE,
};
use crate::support::kept_keys::{copy_kept_keys, read_state_file};
use crate::support::property_failure::fail;

const SEQUENCE_CASES: u32 = 3;
const RACE_CASES: u32 = 2;
const MOST_MOVES: usize = 5;
const UNPROVEN_NAME: &str = "unproven";

#[derive(Clone, Copy, Debug)]
enum Move {
    Join(&'static str),
    Revoke(Index),
    TakeOut(Index),
    LeaveByItself(Index),
    ComeBack,
}

fn any_role_name() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just(CLIENT_ROLE), Just(RUNNER_ROLE)]
}

fn any_move() -> impl Strategy<Value = Move> {
    prop_oneof![
        any_role_name().prop_map(Move::Join),
        any::<Index>().prop_map(Move::Revoke),
        any::<Index>().prop_map(Move::TakeOut),
        any::<Index>().prop_map(Move::LeaveByItself),
        Just(Move::ComeBack),
    ]
}

fn make_move(
    group: &mut ChangingGroup,
    next_move: Move,
) -> Result<(), String> {
    let member_count = group.members.len();
    match next_move {
        Move::Join(role) => group.join(role),
        Move::ComeBack => group.come_back(),
        _ if member_count == 0 => Ok(()),
        Move::Revoke(chosen) => group.revoke(chosen.index(member_count)),
        Move::TakeOut(chosen) => group.take_out(chosen.index(member_count)),
        Move::LeaveByItself(chosen) => {
            let position = chosen.index(member_count);
            if group.members[position].role == RUNNER_ROLE {
                return group.take_out(position);
            }
            group.leave_by_itself(position)
        }
    }
}

fn forget_proofs_of_unproven(state: &mut Value) {
    let devices = state["devices"].as_object_mut();
    for device in devices.into_iter().flat_map(|devices| devices.values_mut())
    {
        if device["name"] == UNPROVEN_NAME {
            device["workspace_proofs"] = json!({});
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEQUENCE_CASES))]

    #[test]
    fn test_key_change_property_who_went_opens_nothing_written_afterwards(
        first_role in any_role_name(),
        moves in proptest::collection::vec(any_move(), 1..=MOST_MOVES),
        last_leaver in any::<Index>(),
    ) {
        let mut group = ChangingGroup::start().map_err(fail)?;
        group.join(first_role).map_err(fail)?;
        group.write().map_err(fail)?;
        for next_move in moves {
            make_move(&mut group, next_move).map_err(fail)?;
            group.write().map_err(fail)?;
        }
        make_move(&mut group, Move::Revoke(last_leaver)).map_err(fail)?;
        group.write().map_err(fail)?;

        for departed in &group.departed {
            let opened =
                group.read_stored(&departed.keyring).map_err(fail)?;
            prop_assert_eq!(&opened, &departed.readable);
            prop_assert!(!opened.is_empty());
        }
        for member in &group.members {
            let opened = group.read_on(member).map_err(fail)?;
            prop_assert_eq!(&opened, &group.written);
        }
        let on_owner =
            group.read_with(&group.prepared.device).map_err(fail)?;
        prop_assert_eq!(&on_owner, &group.written);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RACE_CASES))]

    #[test]
    fn test_key_change_property_two_changes_at_once_end_with_one_key(
        roles in proptest::collection::vec(any_role_name(), 3),
        writes_on_owner in any::<bool>(),
    ) {
        let mut group = ChangingGroup::start().map_err(fail)?;
        group.join(CLIENT_ROLE).map_err(fail)?;
        for role in roles {
            group.join(role).map_err(fail)?;
        }
        group.write().map_err(fail)?;
        let revocation_of = |position: usize| json!({
            "command": "revoke_device",
            "device_id": group.members[position].device_id,
        });
        let kept_keys = [1, 2].map(|position: usize| {
            let device = &group.members[position].device;
            copy_kept_keys(device.data_directory.path())
        });

        let (owner, second) =
            (&group.prepared.device, &group.members[0].device);
        let (first_change, second_change) =
            (revocation_of(1), revocation_of(2));
        let outcomes = thread::scope(|scope| {
            let on_owner = scope.spawn(|| owner.run(&first_change));
            let on_second = scope.spawn(|| second.run(&second_change));
            [on_owner.join(), on_second.join()]
        });
        for outcome in outcomes {
            let changed = outcome.map_err(|_| fail("a change panicked"))?;
            changed.map_err(fail)?;
        }
        group.wait_for_new_key().map_err(fail)?;
        let writer = if writes_on_owner { owner } else { second };
        group.write_on(writer, "afterwards").map_err(fail)?;

        let everything = vec!["afterwards".to_owned(), group.written[0].clone()];
        for position in [0, 3] {
            let opened =
                group.read_on(&group.members[position]).map_err(fail)?;
            prop_assert_eq!(&opened, &everything);
        }
        for kept in kept_keys {
            let opened =
                group.read_stored(&kept.map_err(fail)?).map_err(fail)?;
            prop_assert_eq!(&opened, &group.written);
        }
    }
    #[test]
    fn test_key_change_property_a_row_without_proof_gets_no_new_key(
        role in any_role_name(),
    ) {
        let mut group = ChangingGroup::start().map_err(fail)?;
        group.join(CLIENT_ROLE).map_err(fail)?;
        group.join_as(UNPROVEN_NAME, role).map_err(fail)?;
        group.write().map_err(fail)?;
        let unproven =
            group.members.pop().ok_or_else(|| fail("nobody joined"))?;
        let kept = copy_kept_keys(unproven.device.data_directory.path())
            .map_err(fail)?;
        let _switched_off = unproven.device.stop();
        group
            .prepared
            .server
            .rewrite_stored_state(forget_proofs_of_unproven)
            .map_err(fail)?;

        group.revoke(0).map_err(fail)?;
        let written_before = group.written.clone();
        group.write().map_err(fail)?;

        let server_folder = group.prepared.server.data_folder();
        let state = read_state_file(server_folder).map_err(fail)?;
        let stored = &state["workspace_keys"][&unproven.device_id];
        prop_assert_eq!(&stored[0]["generation"], &json!(0));
        let opened = group.read_stored(&kept).map_err(fail)?;
        prop_assert_eq!(opened, written_before);
        let on_owner =
            group.read_with(&group.prepared.device).map_err(fail)?;
        prop_assert_eq!(&on_owner, &group.written);
    }
}
