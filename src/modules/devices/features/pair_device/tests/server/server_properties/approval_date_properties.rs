use agon_modules::devices::{
    ACCOUNTS, ApprovePairingRequest, ChangeDeviceRoleRequest,
    CreateAccountRequest, Device, DeviceRole, GrantedDevice,
    sign_device_grant, sign_newer_grant,
};
use agon_shared::encryption::{DeviceIdentity, REQUEST_TIMESTAMP_WINDOW};
use agon_shared::ids::WorkspaceId;
use axum::http::{Method, StatusCode};
use chrono::{DateTime, TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::device_role_fixtures::{
    device_role, read_device, read_state, send_role_change,
};
use crate::support::server_properties::fixtures::{
    account_request_for, create_account, grant_for, identity_from_seed,
    pair_device,
};
use crate::support::server_properties::pairing_fixtures::{
    approval_for, approve_path,
};
use crate::support::server_properties::started_pairing::{
    JOINING_SEED, StartedPairing, join_started_pairing,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on, encode_json,
};

const DATE_CASES: u32 = 12;
const FOUNDER_SEED: u8 = 21;
const LONGEST_LEAD_SECONDS: i64 = 100_000_000_000;
const MOST_CHANGES: usize = 4;
const FUTURE_APPROVAL: &str =
    "the approval of the device is dated in the future";

fn far_lead() -> impl Strategy<Value = Option<TimeDelta>> {
    let window = REQUEST_TIMESTAMP_WINDOW.num_seconds();
    let lead = (window + 1..LONGEST_LEAD_SECONDS).prop_map(TimeDelta::seconds);
    proptest::option::weighted(0.8, lead)
}

fn near_lead() -> impl Strategy<Value = TimeDelta> {
    let window = REQUEST_TIMESTAMP_WINDOW.num_seconds();
    (1..=window).prop_map(TimeDelta::seconds)
}

fn date_after(now: DateTime<Utc>, lead: Option<TimeDelta>) -> DateTime<Utc> {
    lead.map_or(DateTime::<Utc>::MAX_UTC, |lead| now + lead)
}

fn plan_role_change(
    approver: &DeviceIdentity,
    device: &Device,
    role: DeviceRole,
    granted_at: DateTime<Utc>,
) -> ChangeDeviceRoleRequest {
    let changed = Device {
        role,
        ..device.clone()
    };
    let granted_device = GrantedDevice::from(&changed);
    ChangeDeviceRoleRequest {
        role,
        grant: sign_device_grant(approver, &granted_device, granted_at),
    }
}

fn check_refused(response: &TestResponse) -> Result<(), TestCaseError> {
    prop_assert_eq!(response.status, StatusCode::FORBIDDEN);
    prop_assert_eq!(response.error_message(), FUTURE_APPROVAL);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DATE_CASES))]

    #[test]
    fn test_create_account_property_no_approval_dated_far_ahead(
        lead in far_lead(),
    ) {
        let test = TestServer::start();
        let founder = identity_from_seed(FOUNDER_SEED);
        let workspace_id = WorkspaceId(Uuid::new_v4());
        let honest = account_request_for(
            &founder, workspace_id, test.read_setup_code(),
        );
        let granted_at = date_after(test.now(), lead);
        let far_ahead = CreateAccountRequest {
            grant: grant_for(&founder, &honest.device, granted_at),
            ..honest.clone()
        };

        let refused = block_on(test.send_unsigned(
            Method::POST, ACCOUNTS, encode_json(&far_ahead),
        ));
        let created = block_on(test.send_unsigned(
            Method::POST, ACCOUNTS, encode_json(&honest),
        ));

        check_refused(&refused)?;
        prop_assert_eq!(created.status, StatusCode::CREATED);
    }

    #[test]
    fn test_approve_pairing_property_no_approval_dated_far_ahead(
        lead in far_lead(),
    ) {
        let test = TestServer::start();
        let (started, _) = join_started_pairing(&test);
        let StartedPairing { account, session, registration } = &started;
        let honest = approval_for(account, &session.code, registration);
        let granted_at = date_after(test.now(), lead);
        let far_ahead = ApprovePairingRequest {
            grant: grant_for(&account.owner, registration, granted_at),
            ..honest.clone()
        };
        let path = approve_path(&session.code);

        let refused = block_on(test.post(&account.owner, &path, &far_ahead));
        let devices_after_refusal = read_state(&test).devices.len();
        let approved = block_on(test.post(&account.owner, &path, &honest));

        check_refused(&refused)?;
        prop_assert_eq!(devices_after_refusal, 1);
        prop_assert_eq!(approved.status, StatusCode::OK);
    }

    #[test]
    fn test_change_device_role_property_only_a_date_far_ahead_is_refused(
        roles in (device_role(), device_role(), device_role()),
        far in far_lead(),
        near in near_lead(),
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        let member = identity_from_seed(JOINING_SEED);
        let (first_role, far_role, near_role) = roles;
        let before = block_on(pair_device(
            &test, &account, &member, "member", first_role,
        ));
        let owner = &account.owner;
        let far_change = plan_role_change(
            owner, &before, far_role, date_after(test.now(), far),
        );
        let near_change = plan_role_change(
            owner, &before, near_role, test.now() + near,
        );

        let refused = block_on(send_role_change(
            &test, owner, &before.id, &far_change,
        ));
        let after_refusal = read_device(&test, &before.id);
        let changed = block_on(send_role_change(
            &test, owner, &before.id, &near_change,
        ));

        check_refused(&refused)?;
        prop_assert_eq!(after_refusal, before);
        prop_assert_eq!(changed.status, StatusCode::OK);
    }

    #[test]
    fn test_change_device_role_property_a_clock_set_back_stops_no_change(
        roles in vec(device_role(), 1..MOST_CHANGES),
        clock_was_ahead in far_lead(),
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        let member = identity_from_seed(JOINING_SEED);
        let owner = &account.owner;
        let clock_was_ahead = clock_was_ahead.unwrap_or(TimeDelta::days(1));
        test.clock.advance(clock_was_ahead);
        let role = DeviceRole::Runner;
        let mut device = block_on(pair_device(
            &test, &account, &member, "member", role,
        ));
        test.clock.advance(-clock_was_ahead);

        for role in roles {
            let wanted = Device { role, ..device.clone() };
            let grant = sign_newer_grant(owner, &wanted, test.now());
            let request = ChangeDeviceRoleRequest { role, grant };
            let changed = block_on(send_role_change(
                &test, owner, &device.id, &request,
            ));
            prop_assert_eq!(changed.status, StatusCode::OK);
            device = changed.json();
        }
    }
}
