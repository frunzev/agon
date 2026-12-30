use agon_modules::devices::{DEVICES, Device};
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::device_role_fixtures::device_role;
use crate::support::server_properties::fixtures::{
    create_account, create_project, identity_from_seed, pair_device,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const LAST_SEEN_CASES: u32 = 12;
const SEEN_SEED: u8 = 74;
const LONGEST_PAUSE_SECONDS: i64 = 86_400;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LAST_SEEN_CASES))]

    #[test]
    fn test_list_devices_property_a_restart_keeps_the_last_seen(
        role in device_role(),
        seconds_until_seen in 1..=LONGEST_PAUSE_SECONDS,
        seconds_until_saved in 0..=LONGEST_PAUSE_SECONDS,
        restart_count in 1..4_usize,
    ) {
        let mut test = TestServer::start();
        let seen = identity_from_seed(SEEN_SEED);

        let (seen_at, listed) = block_on(async {
            let account = create_account(&test).await;
            pair_device(&test, &account, &seen, "seen", role).await;
            test.clock.advance(TimeDelta::seconds(seconds_until_seen));
            test.get(&seen, DEVICES).await;
            let seen_at = test.now();
            test.clock.advance(TimeDelta::seconds(seconds_until_saved));
            create_project(&test, &account).await;
            for _ in 0..restart_count {
                test = test.restart();
            }
            let answer = test.get(&account.owner, DEVICES).await;
            (seen_at, answer.json::<Vec<Device>>())
        });

        let shown = listed
            .iter()
            .find(|device| device.id == seen.device_id())
            .expect("the device is listed");
        prop_assert_eq!(shown.last_seen, seen_at);
    }
}
