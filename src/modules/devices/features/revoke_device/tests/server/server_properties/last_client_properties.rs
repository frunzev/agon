use std::collections::BTreeSet;

use agon_modules::devices::{DeviceRole, StoredState};
use agon_modules::tasks::{RunnerTarget, TaskStatus};
use agon_shared::ids::{RunId, WorkspaceId};
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, save_project_in, start_task,
};
use crate::support::server_properties::device_place_fixtures::remove_from_workspace;
use crate::support::server_properties::device_role_fixtures::change_role;
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, one_agent_task, pair_device,
};
use crate::support::server_properties::helper_device::pair_client;
use crate::support::server_properties::library_access_fixtures::save_library;
use crate::support::server_properties::placed_account::{
    FOUNDER, Memberships, PlacedAccount, any_memberships, open_placed_account,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::{read_state, read_work};
use crate::support::server_properties::test_client::{TestServer, block_on};

const LAST_CLIENT_CASES: u32 = 8;
const MOST_CHANGES: usize = 8;
const MOST_GUESTS: usize = 3;
const FIRST_GUEST_SEED: u8 = 60;
const RUNNER_SEED: u8 = 89;

async fn open_account_with_runner(
    test: &TestServer,
    memberships: &[Vec<bool>],
) -> PlacedAccount {
    let placed = open_placed_account(test, memberships).await;
    let founder = &placed.devices[FOUNDER];
    let runner = identity_from_seed(RUNNER_SEED);
    pair_device(test, founder, &runner, "runner", DeviceRole::Runner).await;
    placed
}

fn open_with_founder_everywhere(
    memberships: Memberships,
) -> (TestServer, PlacedAccount, Memberships) {
    let test = TestServer::start();
    let placed = block_on(open_account_with_runner(&test, &memberships));
    let mut members = memberships;
    members[FOUNDER].fill(true);
    (test, placed, members)
}

fn list_closed_workspaces(test: &TestServer) -> Vec<WorkspaceId> {
    let state = read_state(test);
    let mut closed_ids = Vec::new();
    for workspace in state.workspace_book.list() {
        let is_open = state.devices.values().any(|device| {
            device.role != DeviceRole::Runner
                && device.workspaces.contains(&workspace.id)
        });
        if !is_open {
            closed_ids.push(workspace.id);
        }
    }
    closed_ids
}

fn is_open_without(
    members: &[Vec<bool>],
    device: usize,
    place: usize,
) -> bool {
    let mut others = members.iter().enumerate();
    others.any(|(other, places)| other != device && places[place])
}

fn expect_leaving(
    members: &[Vec<bool>],
    device: usize,
    place: usize,
) -> StatusCode {
    if !members[device][place] {
        return StatusCode::FORBIDDEN;
    }
    if is_open_without(members, device, place) {
        return StatusCode::NO_CONTENT;
    }
    StatusCode::CONFLICT
}

fn expect_becoming_runner(
    members: &[Vec<bool>],
    clients: &BTreeSet<usize>,
    device: usize,
) -> StatusCode {
    if !clients.contains(&device) {
        return StatusCode::FORBIDDEN;
    }
    let closes_a_place = (0..members[device].len()).any(|place| {
        members[device][place] && !is_open_without(members, device, place)
    });
    if closes_a_place || clients.len() == 1 {
        return StatusCode::CONFLICT;
    }
    StatusCode::OK
}

async fn fill_workspace(
    test: &TestServer,
    account: &Account,
    workspace_id: WorkspaceId,
) {
    let project = save_project_in(test, account, workspace_id).await;
    let task = one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None);
    start_task(test, account, task).await;
    let scope = Scope {
        workspaces: WorkspaceScope::OnlyWorkspaces {
            workspaces: vec![workspace_id],
        },
        projects: ProjectScope::AllProjects,
    };
    save_library(test, account, &scope).await;
}

fn forget_progress(mut state: StoredState) -> StoredState {
    state.runs.clear();
    for task in state.tasks.values_mut() {
        task.status = TaskStatus::ToDo;
    }
    state
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LAST_CLIENT_CASES))]

    #[test]
    fn test_remove_workspace_device_property_a_workspace_keeps_a_client(
        memberships in any_memberships(),
        leaves in vec(any::<(Index, Index)>(), 1..=MOST_CHANGES),
    ) {
        let (test, placed, mut members) =
            open_with_founder_everywhere(memberships);

        for (picked_device, picked_place) in leaves {
            let device = picked_device.index(members.len());
            let place = picked_place.index(placed.workspace_ids.len());
            let expected = expect_leaving(&members, device, place);
            let account = &placed.devices[device];

            let answered = block_on(remove_from_workspace(
                &test,
                account,
                placed.workspace_ids[place],
                &account.owner.device_id(),
            ));

            prop_assert_eq!(answered, expected);
            prop_assert!(list_closed_workspaces(&test).is_empty());
            if answered == StatusCode::NO_CONTENT {
                members[device][place] = false;
            }
        }
    }

    #[test]
    fn test_change_device_role_property_a_workspace_keeps_a_client(
        memberships in any_memberships(),
        changes in vec(any::<Index>(), 1..=MOST_CHANGES),
    ) {
        let (test, placed, mut members) =
            open_with_founder_everywhere(memberships);
        let mut clients: BTreeSet<usize> = (0..members.len()).collect();

        for picked_device in changes {
            let device = picked_device.index(members.len());
            let expected = expect_becoming_runner(&members, &clients, device);
            let owner = &placed.devices[device].owner;

            let answered = block_on(change_role(
                &test,
                owner,
                &owner.device_id(),
                DeviceRole::Runner,
            ));

            prop_assert_eq!(answered.status, expected);
            prop_assert!(list_closed_workspaces(&test).is_empty());
            if answered.status == StatusCode::OK {
                clients.remove(&device);
                members[device].fill(false);
            }
        }
    }

    #[test]
    fn test_revoke_device_property_a_revocation_deletes_no_stored_data(
        revoked_flags in vec(any::<bool>(), 1..=MOST_GUESTS),
    ) {
        let test = TestServer::start();
        let (before, after) = block_on(async {
            let account = create_account(&test).await;
            fill_workspace(&test, &account, account.workspace_id).await;
            for (_, seed) in revoked_flags.iter().zip(FIRST_GUEST_SEED..) {
                let guest = pair_client(&test, &account, seed, "guest").await;
                let name = format!("own-{seed}");
                let own_id = create_workspace(&test, &guest, &name).await;
                fill_workspace(&test, &guest, own_id).await;
            }
            let before = read_work(&test);
            for (is_revoked, seed) in
                revoked_flags.iter().zip(FIRST_GUEST_SEED..)
            {
                if *is_revoked {
                    revoke(&test, &account, seed).await;
                }
            }
            (before, read_work(&test))
        });

        let workspace_count = before.workspace_book.list().count();
        prop_assert_eq!(workspace_count, revoked_flags.len() + 1);
        let runs_after: Vec<&RunId> = after.runs.keys().collect();
        let runs_before: Vec<&RunId> = before.runs.keys().collect();
        prop_assert_eq!(runs_after, runs_before);
        prop_assert_eq!(forget_progress(after), forget_progress(before));
    }
}
