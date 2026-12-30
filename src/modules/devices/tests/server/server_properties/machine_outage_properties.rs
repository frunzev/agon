use agon_modules::devices::{
    Device, DeviceRole, RUNNER_PRESENCE_TIMEOUT, report_machine_outages,
};
use agon_shared::answering::ServerError;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    create_account_with_runner, create_silent_runner,
};
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::{
    create_account, heartbeat_with, identity_from_seed, pair_device,
    send_heartbeat,
};
use crate::support::server_properties::server_group_fixtures::start_group;
use crate::support::server_properties::test_client::{TestServer, block_on};

const LONGEST_SILENCE_SECONDS: i64 = 180;
const CLIENT_SEED: u8 = 72;
const RUNNER_SLOTS: u32 = 1;

fn report(
    test: &TestServer,
    watching_since: DateTime<Utc>,
) -> Result<(), TestCaseError> {
    report_machine_outages(&test.server, watching_since)
        .map_err(|error| TestCaseError::fail(error.to_string()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_report_machine_outages_property_a_silent_runner_is_offline(
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
        watch_delay_seconds in 0..LONGEST_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let started_at = test.now();
        let (_account, runner) =
            block_on(create_account_with_runner(&test, RUNNER_SLOTS));
        test.clock.advance(TimeDelta::seconds(silent_seconds));

        let watch_delay = watch_delay_seconds.min(silent_seconds);
        report(&test, started_at + TimeDelta::seconds(watch_delay))?;

        let unheard = TimeDelta::seconds(silent_seconds - watch_delay);
        let is_offline = unheard > RUNNER_PRESENCE_TIMEOUT;
        let offline = read_state(&test).offline_devices;
        prop_assert_eq!(offline.contains(&runner.device_id()), is_offline);
        prop_assert_eq!(offline.len(), usize::from(is_offline));
    }

    #[test]
    fn test_report_machine_outages_property_a_heard_runner_is_back(
        extra_seconds in 1_i64..LONGEST_SILENCE_SECONDS,
        report_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let started_at = test.now();
        let runner = block_on(create_silent_runner(&test, extra_seconds));
        report(&test, started_at)?;
        let outage = read_state(&test);
        for _ in 0..report_count {
            report(&test, started_at)?;
        }
        prop_assert_eq!(read_state(&test), outage.clone());
        prop_assert!(outage.offline_devices.contains(&runner.device_id()));

        let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
        block_on(send_heartbeat(&test, &runner, &heartbeat));
        report(&test, started_at)?;

        let returned = read_state(&test);
        prop_assert!(returned.offline_devices.is_empty());
        for _ in 0..report_count {
            report(&test, started_at)?;
        }
        prop_assert_eq!(read_state(&test), returned);
    }

    #[test]
    fn test_report_machine_outages_property_never_heard_runners_get_time(
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let (_account, runner) =
            block_on(create_account_with_runner(&test, RUNNER_SLOTS));
        test.clock.advance(TimeDelta::days(1));
        let restarted = test.restart();
        let watching_since = restarted.now();
        restarted.clock.advance(TimeDelta::seconds(silent_seconds));

        report(&restarted, watching_since)?;

        let is_offline =
            TimeDelta::seconds(silent_seconds) > RUNNER_PRESENCE_TIMEOUT;
        let offline = read_state(&restarted).offline_devices;
        prop_assert_eq!(offline.contains(&runner.device_id()), is_offline);
    }

    #[test]
    fn test_report_machine_outages_property_plain_clients_may_be_silent(
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let started_at = test.now();
        let _device: Device = block_on(async {
            let account = create_account(&test).await;
            let client = identity_from_seed(CLIENT_SEED);
            let role = DeviceRole::Client;
            pair_device(&test, &account, &client, "laptop", role).await
        });
        let before = read_state(&test);
        test.clock.advance(TimeDelta::seconds(silent_seconds));

        report(&test, started_at)?;

        prop_assert_eq!(read_state(&test), before);
    }

    #[test]
    fn test_report_machine_outages_property_a_silent_backup_is_offline(
        silent_seconds in 0..LONGEST_SILENCE_SECONDS,
    ) {
        let fixture = block_on(start_group());
        let started_at = fixture.active.now();
        let silence = TimeDelta::seconds(silent_seconds);
        fixture.active.clock.advance(silence);

        report(&fixture.active, started_at)?;

        let is_offline = silence > RUNNER_PRESENCE_TIMEOUT;
        let offline = read_state(&fixture.active).offline_devices;
        let backup_id = fixture.backup_device.device_id();
        prop_assert_eq!(offline.contains(&backup_id), is_offline);
        prop_assert!(!offline.contains(&fixture.account.owner.device_id()));
    }

    #[test]
    fn test_report_machine_outages_property_a_backup_server_records_nothing(
        extra_seconds in 1_i64..LONGEST_SILENCE_SECONDS,
    ) {
        let test = TestServer::start();
        let started_at = test.now();
        block_on(create_account_with_runner(&test, RUNNER_SLOTS));
        let silence =
            RUNNER_PRESENCE_TIMEOUT + TimeDelta::seconds(extra_seconds);
        test.clock.advance(silence);
        let before = read_state(&test);
        prop_assert_eq!(test.server.step_down(), Ok(()));

        let reported = report_machine_outages(&test.server, started_at);

        prop_assert_eq!(reported, Err(ServerError::NotActive));
        prop_assert_eq!(read_state(&test), before);
    }
}
