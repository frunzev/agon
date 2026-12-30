use agon_modules::devices::DeviceRole;
use agon_shared::encryption::DeviceIdentity;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::device_place_fixtures::{
    DevicePlace, EVERYWHERE, any_place, pair_device_in,
};
use crate::support::server_properties::device_role_fixtures::backup_path;
use crate::support::server_properties::fixtures::identity_from_seed;
use crate::support::server_properties::helper_device::HELPER_SEED;
use crate::support::server_properties::library_access_fixtures::OTHER_NAME;
use crate::support::server_properties::outsider_access_properties::{
    Neighbours, start_neighbours,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    BACKUP_ENDPOINT_FILL, found_group_on, join_group, member_for, replica_path,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const KEEPER_CASES: u32 = 8;
const KEEPER_SEED: u8 = 43;
const LATER_NAME: &str = "later";
const MISSING_WORKSPACE_PROBLEM: &str =
    "a backup holds every workspace; add this device to all of them first";

struct KeeperDesk {
    test: TestServer,
    neighbours: Neighbours,
    keeper: DeviceIdentity,
    keeper_server: TestServer,
}

async fn open_keeper_desk(place: DevicePlace) -> KeeperDesk {
    let test = TestServer::start();
    let neighbours = start_neighbours(&test, OTHER_NAME).await;
    found_group_on(&test, &neighbours.owner);
    let keeper = identity_from_seed(KEEPER_SEED);
    let role = DeviceRole::Client;
    pair_device_in(&test, &neighbours, &keeper, role, place).await;
    KeeperDesk {
        test,
        neighbours,
        keeper,
        keeper_server: TestServer::start(),
    }
}

impl KeeperDesk {
    async fn join(&self) -> StatusCode {
        let member = member_for(
            &self.keeper,
            &self.keeper_server,
            BACKUP_ENDPOINT_FILL,
            self.test.now(),
        );
        join_group(&self.test, &self.keeper, member).await.status
    }

    async fn copy(&self) -> StatusCode {
        let path = replica_path(0);
        self.test.get(&self.keeper, &path).await.status
    }

    async fn change_backup(
        &self,
        caller: &DeviceIdentity,
        method: Method,
    ) -> StatusCode {
        let path = backup_path(&self.keeper.device_id());
        let answer = self.test.send_signed(caller, method, &path, Vec::new());
        answer.await.status
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEEPER_CASES))]

    #[test]
    fn test_admit_member_property_only_a_device_in_every_workspace_joins(
        place in any_place(),
    ) {
        let (statuses, before, after) = block_on(async {
            let desk = open_keeper_desk(place).await;
            let before = read_state(&desk.test);
            let statuses = [desk.join().await, desk.copy().await];
            (statuses, before, read_state(&desk.test))
        });

        if place.is_in_shared && place.is_in_other {
            prop_assert_eq!(statuses, [StatusCode::OK; 2]);
        } else {
            prop_assert_eq!(statuses, [StatusCode::FORBIDDEN; 2]);
            prop_assert_eq!(after, before);
        }
    }

    #[test]
    fn test_require_whole_account_property_an_empty_workspace_does_not_count(
        is_guest_revoked in any::<bool>(),
    ) {
        let joined = block_on(async {
            let desk = open_keeper_desk(EVERYWHERE).await;
            let guest = &desk.neighbours.outsider;
            create_workspace(&desk.test, guest, LATER_NAME).await;
            if is_guest_revoked {
                revoke(&desk.test, &desk.neighbours.owner, HELPER_SEED).await;
            }
            desk.join().await
        });

        let expected = if is_guest_revoked {
            StatusCode::OK
        } else {
            StatusCode::FORBIDDEN
        };
        prop_assert_eq!(joined, expected);
    }

    #[test]
    fn test_request_backup_property_only_a_device_that_reaches_it_asks(
        place in any_place(),
    ) {
        let (by_guest, by_owner, before, after_guest) = block_on(async {
            let desk = open_keeper_desk(place).await;
            let guest = &desk.neighbours.outsider.owner;
            let owner = &desk.neighbours.owner.owner;
            let before = read_state(&desk.test);
            let by_guest = desk.change_backup(guest, Method::PUT).await;
            let after_guest = read_state(&desk.test);
            let by_owner = desk.change_backup(owner, Method::PUT).await;
            (by_guest, by_owner, before, after_guest)
        });

        let is_everywhere = place.is_in_shared && place.is_in_other;
        let expected = if is_everywhere {
            StatusCode::OK
        } else {
            StatusCode::FORBIDDEN
        };
        prop_assert_eq!(by_guest, StatusCode::FORBIDDEN);
        prop_assert_eq!(after_guest, before);
        prop_assert_eq!(by_owner, expected);
    }

    #[test]
    fn test_request_backup_property_a_refusal_says_what_to_do_first(
        place in any_place(),
    ) {
        let is_everywhere = place.is_in_shared && place.is_in_other;
        prop_assume!(!is_everywhere);
        let answer = block_on(async {
            let desk = open_keeper_desk(place).await;
            let owner = &desk.neighbours.owner.owner;
            let path = backup_path(&desk.keeper.device_id());
            let asked = desk.test.send_signed(
                owner,
                Method::PUT,
                &path,
                Vec::new(),
            );
            asked.await
        });

        prop_assert_eq!(answer.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(answer.error_message(), MISSING_WORKSPACE_PROBLEM);
    }

    #[test]
    fn test_withdraw_backup_property_only_a_device_that_reaches_it_drops(
        has_joined in any::<bool>(),
    ) {
        let (by_guest, by_owner, before, after_guest) = block_on(async {
            let desk = open_keeper_desk(EVERYWHERE).await;
            let guest = &desk.neighbours.outsider.owner;
            let owner = &desk.neighbours.owner.owner;
            desk.change_backup(owner, Method::PUT).await;
            if has_joined {
                desk.join().await;
            }
            let before = read_state(&desk.test);
            let by_guest = desk.change_backup(guest, Method::DELETE).await;
            let after_guest = read_state(&desk.test);
            let by_owner = desk.change_backup(owner, Method::DELETE).await;
            (by_guest, by_owner, before, after_guest)
        });

        prop_assert_eq!(by_guest, StatusCode::FORBIDDEN);
        prop_assert_eq!(after_guest, before);
        prop_assert_eq!(by_owner, StatusCode::OK);
    }

    #[test]
    fn test_admit_member_property_a_later_workspace_keeps_the_backup(
        has_joined in any::<bool>(),
    ) {
        let statuses = block_on(async {
            let desk = open_keeper_desk(EVERYWHERE).await;
            let owner = &desk.neighbours.owner;
            desk.change_backup(&owner.owner, Method::PUT).await;
            if has_joined {
                desk.join().await;
            }
            create_workspace(&desk.test, owner, LATER_NAME).await;
            [desk.join().await, desk.copy().await]
        });

        prop_assert_eq!(statuses, [StatusCode::OK; 2]);
    }
}
