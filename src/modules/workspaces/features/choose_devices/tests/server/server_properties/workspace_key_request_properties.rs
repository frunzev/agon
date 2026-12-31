use agon_modules::devices::DeviceRole;
use agon_modules::workspaces::{
    ChangeWorkspaceKeyRequest, MOST_KEY_CHANGES_A_DAY,
};
use agon_shared::encryption::{DeviceIdentity, LONGEST_KEY_CHAIN};
use agon_shared::ids::WorkspaceId;
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::choose_devices::server::server_properties::workspace_key_fixtures::{
    change_for, list_present_members, send_key_change,
};
use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::helper_device::pair_helper;
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const REFUSAL_CASES: u32 = 48;
const RACING_CASES: u32 = 12;
const RUNNER_SEED: u8 = 31;
const REVOKED_SEED: u8 = 32;
const FIRST_GENERATION: u64 = 0;
const FIRST_LEAP: u64 = MOST_KEY_CHANGES_A_DAY as u64;
const FIRST_IMPOSSIBLE: u64 = LONGEST_KEY_CHAIN as u64 - 1;

#[derive(Debug)]
struct SharedWorkspace {
    account: Account,
    helper: Account,
    runner: DeviceIdentity,
    revoked: DeviceIdentity,
}

#[derive(Clone, Copy, Debug)]
enum Flaw {
    OtherGeneration(u64),
    KeyOfOtherGeneration(u64),
    KeyOfOtherWorkspace(u128),
    MissingMember,
    MemberNamedTwice,
    MemberAlsoLeftOut,
    CallerLeftOut,
    RevokedRecipient,
    UnknownLeftOut,
    RunnerCaller,
    RevokedCaller,
    OwnerOutside,
}

fn any_flaw() -> impl Strategy<Value = Flaw> {
    prop_oneof![
        prop_oneof![
            FIRST_LEAP..FIRST_IMPOSSIBLE,
            FIRST_IMPOSSIBLE..=u64::MAX,
        ]
        .prop_map(Flaw::OtherGeneration),
        any::<u64>()
            .prop_filter("another generation", |generation| *generation != 1)
            .prop_map(Flaw::KeyOfOtherGeneration),
        any::<u128>().prop_map(Flaw::KeyOfOtherWorkspace),
        Just(Flaw::MissingMember),
        Just(Flaw::MemberNamedTwice),
        Just(Flaw::MemberAlsoLeftOut),
        Just(Flaw::CallerLeftOut),
        Just(Flaw::RevokedRecipient),
        Just(Flaw::UnknownLeftOut),
        Just(Flaw::RunnerCaller),
        Just(Flaw::RevokedCaller),
        Just(Flaw::OwnerOutside),
    ]
}

async fn open_shared_workspace(test: &TestServer) -> SharedWorkspace {
    let account = create_account(test).await;
    let helper = pair_helper(test, &account).await;
    let runner = identity_from_seed(RUNNER_SEED);
    pair_device(test, &account, &runner, "runner", DeviceRole::Runner).await;
    let revoked = identity_from_seed(REVOKED_SEED);
    pair_device(test, &account, &revoked, "lost", DeviceRole::Client).await;
    revoke(test, &account, REVOKED_SEED).await;
    SharedWorkspace {
        account,
        helper,
        runner,
        revoked,
    }
}

fn spoil(
    change: &mut ChangeWorkspaceKeyRequest,
    shared: &SharedWorkspace,
    flaw: Flaw,
) {
    let runner_id = shared.runner.device_id();
    let owner_id = shared.account.owner.device_id();
    match flaw {
        Flaw::OtherGeneration(generation) => {
            let workspace_id = shared.account.workspace_id;
            let recipients: Vec<_> = change
                .new_keys
                .iter()
                .map(|new_key| new_key.device_id.clone())
                .collect();
            *change = change_for(workspace_id, generation, &recipients);
        }
        Flaw::KeyOfOtherGeneration(generation) => {
            change.new_keys[0].sealed_workspace_key.generation = generation;
        }
        Flaw::KeyOfOtherWorkspace(number) => {
            change.new_keys[0].sealed_workspace_key.workspace_id =
                WorkspaceId(Uuid::from_u128(number));
        }
        Flaw::MissingMember => {
            change.new_keys.retain(|key| key.device_id != runner_id);
        }
        Flaw::MemberNamedTwice => {
            change.new_keys.push(change.new_keys[0].clone());
        }
        Flaw::MemberAlsoLeftOut => change.left_out.push(runner_id),
        Flaw::CallerLeftOut => {
            change.new_keys.retain(|key| key.device_id != owner_id);
            change.left_out.push(owner_id);
        }
        Flaw::RevokedRecipient => {
            let mut extra_key = change.new_keys[0].clone();
            extra_key.device_id = shared.revoked.device_id();
            change.new_keys.push(extra_key);
        }
        Flaw::UnknownLeftOut => {
            change.left_out.push(shared.revoked.device_id());
        }
        Flaw::RunnerCaller | Flaw::RevokedCaller | Flaw::OwnerOutside => {}
    }
}

fn expect_refusal(flaw: Flaw) -> StatusCode {
    match flaw {
        Flaw::OtherGeneration(FIRST_IMPOSSIBLE..)
        | Flaw::KeyOfOtherGeneration(_)
        | Flaw::KeyOfOtherWorkspace(_) => StatusCode::UNPROCESSABLE_ENTITY,
        Flaw::RunnerCaller | Flaw::RevokedCaller | Flaw::OwnerOutside => {
            StatusCode::FORBIDDEN
        }
        _ => StatusCode::CONFLICT,
    }
}

fn choose_sender(shared: &SharedWorkspace, flaw: Flaw) -> &DeviceIdentity {
    match flaw {
        Flaw::RunnerCaller => &shared.runner,
        Flaw::RevokedCaller => &shared.revoked,
        Flaw::OwnerOutside => &shared.helper.owner,
        _ => &shared.account.owner,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_change_workspace_key_property_a_wrong_change_changes_nothing(
        flaw in any_flaw(),
    ) {
        let test = TestServer::start();
        let (answer, before) = block_on(async {
            let shared = open_shared_workspace(&test).await;
            let mut workspace_id = shared.account.workspace_id;
            if matches!(flaw, Flaw::OwnerOutside) {
                workspace_id =
                    create_workspace(&test, &shared.account, "own").await;
            }
            let members = list_present_members(&test, workspace_id);
            let mut change =
                change_for(workspace_id, FIRST_GENERATION, &members);
            spoil(&mut change, &shared, flaw);
            let before = read_state(&test);
            let sender = choose_sender(&shared, flaw);
            let answer =
                send_key_change(&test, sender, workspace_id, &change).await;
            (answer, before)
        });

        prop_assert_eq!(answer.status, expect_refusal(flaw), "{:?}", answer);
        prop_assert_eq!(read_state(&test), before);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RACING_CASES))]

    #[test]
    fn test_change_workspace_key_property_one_of_many_same_changes_wins(
        starts_with_helper in any::<bool>(),
    ) {
        let test = TestServer::start();
        let statuses = block_on(async {
            let shared = open_shared_workspace(&test).await;
            let workspace_id = shared.account.workspace_id;
            let members = list_present_members(&test, workspace_id);
            let change = change_for(workspace_id, FIRST_GENERATION, &members);
            let mut senders = [&shared.account.owner, &shared.helper.owner];
            if starts_with_helper {
                senders.reverse();
            }
            let first =
                send_key_change(&test, senders[0], workspace_id, &change);
            let second =
                send_key_change(&test, senders[1], workspace_id, &change);
            let (first, second) = tokio::join!(first, second);
            [first.status, second.status]
        });

        let wins = statuses
            .iter()
            .filter(|status| **status == StatusCode::NO_CONTENT);
        prop_assert_eq!(wins.count(), 1);
        prop_assert!(statuses.contains(&StatusCode::CONFLICT));
    }
}
