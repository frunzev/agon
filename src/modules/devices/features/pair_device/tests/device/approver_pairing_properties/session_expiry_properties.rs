use agon_modules::devices::PAIRING_SESSION_LIFETIME;
use chrono::TimeDelta;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestCaseResult, TestRunner};
use serde_json::{Value, json};

use crate::pair_device::device::approver_pairing_properties::skipping_clock_server::SkippingClockServer;
use crate::support::approver_pairing_properties::approver_desk::{
    read_join_state, start_pairing,
};
use crate::support::json_text::read_text;
use crate::support::pairing_steps::join_at_address;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const EXPIRY_CASES: u32 = 1;
const MOST_SECONDS_PAST_EXPIRY: i64 = 3_600;
const EXPIRED_SESSION_MESSAGE: &str = "the pairing session has expired";
const EXPIRED_STATE: &str = "expired";

struct ExpiringDesk {
    server: SkippingClockServer,
    approver: TestDevice,
}

impl ExpiringDesk {
    fn open() -> Result<Self, String> {
        let server = SkippingClockServer::start()?;
        let approver = TestDevice::start()?;
        approver.run(&server.build_create_account_command()?)?;
        Ok(Self { server, approver })
    }

    fn show_code(&self) -> Result<String, String> {
        let session = start_pairing(&self.approver)?;
        read_text(&session, "/display_code")
    }

    fn join(
        &self,
        joiner: &TestDevice,
        display_code: &str,
    ) -> Result<Value, String> {
        join_at_address(joiner, &self.server.address, display_code)
    }
}

fn check_past_expiry(
    check: impl Fn(&ExpiringDesk, TimeDelta) -> TestCaseResult,
) {
    let desk = match ExpiringDesk::open() {
        Ok(desk) => desk,
        Err(problem) => panic!("the expiring desk opens: {problem}"),
    };
    let mut runner = TestRunner::new(Config::with_cases(EXPIRY_CASES));

    let outcome = runner.run(&(0..=MOST_SECONDS_PAST_EXPIRY), |seconds| {
        check(
            &desk,
            PAIRING_SESSION_LIFETIME + TimeDelta::seconds(seconds),
        )
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_join_with_code_property_an_expired_code_admits_nobody() {
    check_past_expiry(|desk, past_expiry| {
        let display_code = desk.show_code().map_err(fail)?;
        let joiner = TestDevice::start().map_err(fail)?;

        let expired_join = desk.server.run_skipped_ahead(past_expiry, || {
            desk.join(&joiner, &display_code)
        });
        let live_join = desk.join(&joiner, &display_code);

        let refusal = expired_join.err().unwrap_or_default();
        prop_assert!(refusal.contains(EXPIRED_SESSION_MESSAGE), "{}", refusal);
        prop_assert!(live_join.is_ok(), "{:?}", live_join);
        Ok(())
    });
}

#[test]
fn test_read_join_status_property_a_join_expires_with_its_code() {
    check_past_expiry(|desk, past_expiry| {
        let display_code = desk.show_code().map_err(fail)?;
        let joiner = TestDevice::start().map_err(fail)?;
        desk.join(&joiner, &display_code).map_err(fail)?;

        let join_state = desk
            .server
            .run_skipped_ahead(past_expiry, || read_join_state(&joiner));

        prop_assert_eq!(join_state, Ok(json!(EXPIRED_STATE)));
        Ok(())
    });
}
