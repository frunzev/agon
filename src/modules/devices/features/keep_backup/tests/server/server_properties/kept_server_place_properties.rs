use axum::http::{Method, StatusCode};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::keep_backup::server::server_properties::removed_keeper_properties::ACTIVE_HOST_STAYS;
use crate::support::server_properties::deletion_fixtures::workspace_path;
use crate::support::server_properties::device_role_fixtures::backup_path;
use crate::support::server_properties::placed_account::{
    FOUNDER, MOST_WORKSPACES, PlacedAccount, open_placed_account,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    BACKUP_ENDPOINT_FILL, found_group_on, join_as_backup,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const KEPT_PLACE_CASES: u32 = 8;
const KEEPER: usize = 1;
const BACKUP_COMES_FIRST: &str =
    "this device keeps a backup of the app server; stop the backup first";

struct ServerDesk {
    test: TestServer,
    placed: PlacedAccount,
}

async fn open_server_desk(workspace_count: usize) -> ServerDesk {
    let test = TestServer::start();
    let memberships = vec![vec![true; workspace_count]; KEEPER + 1];
    let placed = open_placed_account(&test, &memberships).await;
    found_group_on(&test, &placed.devices[FOUNDER]);
    ServerDesk { test, placed }
}

impl ServerDesk {
    async fn change_backup(&self, method: Method) {
        let keeper_id = self.placed.devices[KEEPER].owner.device_id();
        let founder = &self.placed.devices[FOUNDER].owner;
        let path = backup_path(&keeper_id);
        let change = self.test.send_signed(founder, method, &path, vec![]);
        let changed = change.await;
        assert_eq!(changed.status, StatusCode::OK, "{changed:?}");
    }

    async fn join_backup(&self) {
        let keeper = &self.placed.devices[KEEPER].owner;
        let join = join_as_backup(&self.test, keeper, BACKUP_ENDPOINT_FILL);
        let joined = join.await;
        assert_eq!(joined.status, StatusCode::OK, "{joined:?}");
    }

    async fn take_out(
        &self,
        caller: usize,
        member: usize,
        place: usize,
    ) -> TestResponse {
        let devices = &self.placed.devices;
        let member_id = devices[member].owner.device_id();
        let workspace = workspace_path(self.placed.workspace_ids[place]);
        let path = format!("{workspace}/devices/{}", member_id.0);
        self.test.delete(&devices[caller].owner, &path).await
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEPT_PLACE_CASES))]

    #[test]
    fn test_refuse_server_keeper_property_a_backup_stays_in_its_workspaces(
        workspace_count in 1..=MOST_WORKSPACES,
        place_pick in any::<Index>(),
        caller in FOUNDER..=KEEPER,
        is_only_asked in any::<bool>(),
    ) {
        let place = place_pick.index(workspace_count);
        let (refused, is_unchanged, allowed) = block_on(async {
            let desk = open_server_desk(workspace_count).await;
            if is_only_asked {
                desk.change_backup(Method::PUT).await;
            } else {
                desk.join_backup().await;
            }
            let before = read_state(&desk.test);
            let refused = desk.take_out(caller, KEEPER, place).await;
            let is_unchanged = read_state(&desk.test) == before;
            desk.change_backup(Method::DELETE).await;
            let allowed = desk.take_out(caller, KEEPER, place).await;
            (refused, is_unchanged, allowed)
        });

        prop_assert_eq!(refused.status, StatusCode::CONFLICT);
        prop_assert_eq!(refused.error_message(), BACKUP_COMES_FIRST);
        prop_assert!(is_unchanged);
        prop_assert_eq!(allowed.status, StatusCode::NO_CONTENT);
    }

    #[test]
    fn test_refuse_active_host_property_it_stays_in_its_workspaces(
        workspace_count in 1..=MOST_WORKSPACES,
        place_pick in any::<Index>(),
        caller in FOUNDER..=KEEPER,
    ) {
        let place = place_pick.index(workspace_count);
        let (refused, is_unchanged) = block_on(async {
            let desk = open_server_desk(workspace_count).await;
            let before = read_state(&desk.test);
            let refused = desk.take_out(caller, FOUNDER, place).await;
            (refused, read_state(&desk.test) == before)
        });

        prop_assert_eq!(refused.status, StatusCode::CONFLICT);
        prop_assert_eq!(refused.error_message(), ACTIVE_HOST_STAYS);
        prop_assert!(is_unchanged);
    }
}
