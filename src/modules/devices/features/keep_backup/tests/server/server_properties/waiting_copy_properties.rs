use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::SERVER_GROUP_MEMBER;
use axum::http::StatusCode;
use proptest::prelude::*;
use proptest::sample::Index;
use tokio::task::{JoinSet, yield_now};

use crate::support::server_properties::device_role_fixtures::{
    DEVICE_PLACE, backup_path,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed,
};
use crate::support::server_properties::helper_device::pair_client;
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    BACKUP_ENDPOINT_FILL, found_group_on, join_as_backup, replica_path,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const WAITING_COPY_CASES: u32 = 8;
const MOST_KEEPERS: u8 = 3;
const FIRST_KEEPER_SEED: u8 = 100;
const LONG_WAIT: Duration = Duration::from_secs(5);

#[derive(Clone, Copy, Debug)]
enum WayOut {
    ByItself,
    ByTheOwner,
    Revoked,
}

fn any_way_out() -> impl Strategy<Value = WayOut> {
    prop_oneof![
        Just(WayOut::ByItself),
        Just(WayOut::ByTheOwner),
        Just(WayOut::Revoked),
    ]
}

async fn add_keepers(test: &TestServer, owner: &Account, keeper_count: u8) {
    for position in 0..keeper_count {
        let seed = FIRST_KEEPER_SEED + position;
        let name = format!("keeper-{position}");
        let keeper = pair_client(test, owner, seed, &name).await;
        let endpoint_fill = BACKUP_ENDPOINT_FILL + position;
        let joined = join_as_backup(test, &keeper.owner, endpoint_fill).await;
        assert_eq!(joined.status, StatusCode::OK, "{joined:?}");
    }
}

fn begin_copies(
    test: &Arc<TestServer>,
    keeper_count: u8,
) -> JoinSet<(u8, StatusCode)> {
    let path = replica_path(read_state(test).revision);
    let mut copies = JoinSet::new();
    for position in 0..keeper_count {
        let test = Arc::clone(test);
        let path = path.clone();
        copies.spawn(async move {
            let keeper = identity_from_seed(FIRST_KEEPER_SEED + position);
            (position, test.get(&keeper, &path).await.status)
        });
    }
    copies
}

async fn take_keeper_out(
    test: &TestServer,
    owner: &Account,
    position: u8,
    way_out: WayOut,
) {
    let seed = FIRST_KEEPER_SEED + position;
    let keeper = identity_from_seed(seed);
    let keeper_id = keeper.device_id();
    match way_out {
        WayOut::ByItself => {
            let path = SERVER_GROUP_MEMBER.replace(DEVICE_PLACE, &keeper_id.0);
            let left = test.delete(&keeper, &path).await;
            assert_eq!(left.status, StatusCode::OK, "{left:?}");
        }
        WayOut::ByTheOwner => {
            let path = backup_path(&keeper_id);
            let dropped = test.delete(&owner.owner, &path).await;
            assert_eq!(dropped.status, StatusCode::OK, "{dropped:?}");
        }
        WayOut::Revoked => revoke(test, owner, seed).await,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WAITING_COPY_CASES))]

    #[test]
    fn test_fetch_replica_property_a_waiting_copy_ends_with_the_membership(
        keeper_count in 1..=MOST_KEEPERS,
        leaver_pick in any::<Index>(),
        way_out in any_way_out(),
    ) {
        let leaver_position = leaver_pick.index(usize::from(keeper_count));
        let leaver = u8::try_from(leaver_position)?;

        let statuses = block_on(async {
            let test = TestServer::start_with_long_poll_timeout(LONG_WAIT);
            let test = Arc::new(test);
            let owner = create_account(&test).await;
            found_group_on(&test, &owner);
            add_keepers(&test, &owner, keeper_count).await;

            let mut copies = begin_copies(&test, keeper_count);
            yield_now().await;
            let early_copy = copies.try_join_next();
            assert!(early_copy.is_none(), "{early_copy:?}");
            take_keeper_out(&test, &owner, leaver, way_out).await;
            copies.join_all().await
        });

        for (position, status) in statuses {
            let expected = if position == leaver {
                StatusCode::FORBIDDEN
            } else {
                StatusCode::OK
            };
            prop_assert_eq!(status, expected);
        }
    }
}
