use agon_modules::devices::ACCOUNTS;
use agon_shared::ids::WorkspaceId;
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::device_place_fixtures::{
    add_to_workspace, remove_from_workspace,
};
use crate::support::server_properties::fixtures::{Account, create_account};
use crate::support::server_properties::helper_device::pair_client;
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::TestServer;

pub type Memberships = Vec<Vec<bool>>;

pub const FOUNDER: usize = 0;
pub const MOST_WORKSPACES: usize = 3;
const MOST_DEVICES: usize = 4;
const FIRST_SEED: u8 = 90;

#[derive(Debug)]
pub struct PlacedAccount {
    pub devices: Vec<Account>,
    pub workspace_ids: Vec<WorkspaceId>,
}

pub fn any_memberships() -> impl Strategy<Value = Memberships> {
    (1..=MOST_WORKSPACES).prop_flat_map(|workspace_count| {
        vec(vec(any::<bool>(), workspace_count), 1..=MOST_DEVICES)
    })
}

pub fn is_in_every_used_workspace(
    memberships: &[Vec<bool>],
    device: usize,
) -> bool {
    let own_places = &memberships[device];
    let misses_a_used_one = memberships.iter().any(|places| {
        let mut pairs = places.iter().zip(own_places);
        pairs.any(|(is_used, is_own)| *is_used && !is_own)
    });
    own_places.contains(&true) && !misses_a_used_one
}

pub async fn open_placed_account(
    test: &TestServer,
    memberships: &[Vec<bool>],
) -> PlacedAccount {
    let founder = create_account(test).await;
    let mut workspace_ids = vec![founder.workspace_id];
    for place in 1..memberships[FOUNDER].len() {
        let name = format!("place-{place}");
        workspace_ids.push(create_workspace(test, &founder, &name).await);
    }
    let mut placed = PlacedAccount {
        devices: vec![founder],
        workspace_ids,
    };
    let later_memberships = memberships.iter().skip(1);
    for (is_member_of, seed) in later_memberships.zip(FIRST_SEED..) {
        let pairing = pair_placed_device(test, &placed, is_member_of, seed);
        placed.devices.push(pairing.await);
    }
    placed
}

async fn pair_placed_device(
    test: &TestServer,
    placed: &PlacedAccount,
    is_member_of: &[bool],
    seed: u8,
) -> Account {
    let founder = &placed.devices[FOUNDER];
    let name = format!("device-{seed}");
    let device = pair_client(test, founder, seed, &name).await;
    let device_id = device.owner.device_id();
    let workspace_ids = placed.workspace_ids.iter();
    for (workspace_id, is_member) in workspace_ids.zip(is_member_of) {
        if *is_member && *workspace_id != founder.workspace_id {
            let added =
                add_to_workspace(test, founder, *workspace_id, &device_id)
                    .await;
            assert_eq!(added, StatusCode::OK);
        }
    }
    if !is_member_of[0] {
        take_out(test, founder, founder.workspace_id, &device).await;
    }
    test.get(&device.owner, ACCOUNTS).await;
    device
}

pub fn leave_unmarked_places(
    test: &TestServer,
    placed: &PlacedAccount,
    memberships: &[Vec<bool>],
) -> TestServer {
    let founder_id = placed.devices[FOUNDER].owner.device_id();
    let workspace_ids = placed.workspace_ids.iter();
    let founder_places = workspace_ids.zip(&memberships[FOUNDER]);
    restart_after_change(test, |state| {
        let founder = state.devices.get_mut(&founder_id);
        let founder = founder.expect("the founder is known");
        for (workspace_id, stays) in founder_places {
            if !stays {
                founder.workspaces.retain(|kept| kept != workspace_id);
                founder.workspace_proofs.remove(workspace_id);
            }
        }
    })
}

async fn take_out(
    test: &TestServer,
    caller: &Account,
    workspace_id: WorkspaceId,
    member: &Account,
) {
    let member_id = member.owner.device_id();
    let removed =
        remove_from_workspace(test, caller, workspace_id, &member_id).await;
    assert_eq!(removed, StatusCode::NO_CONTENT);
}
