use axum::http::{Method, StatusCode};
use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::accounts::{
    ApprovePairingRequest, ChangeDeviceRoleRequest, CreateAccountRequest,
    DeviceRegistration, JoinStatus,
};
use orchestration_api::routes::{ACCOUNTS, DEVICES};
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::device_grant::GrantedDevice;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_security::device_grants::{
    sign_device_grant, verify_device_grant,
};
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::trust_record::TrustRecord;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::device_role_fixtures::{
    change_role, device_role, next_grant_time, read_device, read_state,
    send_role_change,
};
use crate::fixtures::{
    Account, account_request_for, create_account, grant_for,
    identity_from_seed, pair_device, registration_for,
};
use crate::grant_samples::{REFUSED_GRANT, any_flaw, flawed_grant};
use crate::pairing_fixtures::{
    approval_for, approve_path, read_join_status, transcript_for,
};
use crate::started_pairing::{
    JOINING_SEED, StartedPairing, join_started_pairing,
};
use crate::test_client::{TestServer, block_on, encode_json};

const GRANT_CASES: u32 = 12;
const FOUNDER_SEED: u8 = 21;
const FIRST_MEMBER_SEED: u8 = 50;
const RUNNER_NAME: &str = "gpu-box";
const NEEDS_A_CLIENT: &str = "only a client device can create the account";
const LONGEST_INTRODUCTION: usize = 300;
const LONGEST_DELAY_SECONDS: i64 = 100_000;

fn plan_first_account(
    test: &TestServer,
) -> (DeviceIdentity, CreateAccountRequest) {
    let founder = identity_from_seed(FOUNDER_SEED);
    let workspace_id = WorkspaceId(Uuid::new_v4());
    let setup_code = test.read_setup_code();
    let planned = account_request_for(&founder, workspace_id, setup_code);
    (founder, planned)
}

fn pair_named_runner(test: &TestServer) -> (Account, Device) {
    let account = block_on(create_account(test));
    let runner = identity_from_seed(JOINING_SEED);
    let role = DeviceRole::Runner;
    let paired =
        block_on(pair_device(test, &account, &runner, RUNNER_NAME, role));
    (account, paired)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GRANT_CASES))]

    #[test]
    fn test_create_account_property_only_its_own_approval_opens_it(
        flaw in any_flaw(),
    ) {
        let test = TestServer::start();
        let (founder, honest) = plan_first_account(&test);
        let forged = CreateAccountRequest {
            grant: flawed_grant(flaw, &founder, &honest.device, test.now()),
            ..honest.clone()
        };

        let refused = block_on(test.send_unsigned(
            Method::POST, ACCOUNTS, encode_json(&forged),
        ));
        let devices_after_refusal = read_state(&test).devices.len();
        let created = block_on(test.send_unsigned(
            Method::POST, ACCOUNTS, encode_json(&honest),
        ));

        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(refused.error_message(), REFUSED_GRANT);
        prop_assert_eq!(devices_after_refusal, 0);
        prop_assert_eq!(created.status, StatusCode::CREATED);
        let stored = read_device(&test, &founder.device_id());
        prop_assert_eq!(stored.grant, Some(honest.grant));
    }

    #[test]
    fn test_create_account_property_a_runner_alone_opens_nothing(
        attempt_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let (founder, honest) = plan_first_account(&test);
        let device = DeviceRegistration {
            role: DeviceRole::Runner,
            ..honest.device.clone()
        };
        let as_runner = CreateAccountRequest {
            grant: grant_for(&founder, &device, test.now()),
            device,
            ..honest.clone()
        };

        for _ in 0..attempt_count {
            let refused = block_on(test.send_unsigned(
                Method::POST, ACCOUNTS, encode_json(&as_runner),
            ));
            prop_assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
            prop_assert_eq!(refused.error_message(), NEEDS_A_CLIENT);
        }
        let devices_after_refusals = read_state(&test).devices.len();
        let created = block_on(test.send_unsigned(
            Method::POST, ACCOUNTS, encode_json(&honest),
        ));

        prop_assert_eq!(devices_after_refusals, 0);
        prop_assert_eq!(created.status, StatusCode::CREATED);
    }

    #[test]
    fn test_approve_pairing_property_only_a_matching_approval_lets_in(
        flaw in any_flaw(),
    ) {
        let test = TestServer::start();
        let (started, _) = join_started_pairing(&test);
        let StartedPairing { account, session, registration } = &started;
        let honest = approval_for(account, &session.code, registration);
        let forged = ApprovePairingRequest {
            grant: flawed_grant(
                flaw, &account.owner, registration, test.now(),
            ),
            ..honest.clone()
        };
        let path = approve_path(&session.code);

        let refused = block_on(test.post(&account.owner, &path, &forged));
        let devices_after_refusal = read_state(&test).devices.len();
        let approved = block_on(test.post(&account.owner, &path, &honest));

        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(refused.error_message(), REFUSED_GRANT);
        prop_assert_eq!(devices_after_refusal, 1);
        prop_assert_eq!(approved.status, StatusCode::OK);
        let joined: Device = approved.json();
        prop_assert_eq!(joined.grant, Some(honest.grant));
    }

    #[test]
    fn test_show_join_status_property_the_approval_reaches_the_joiner(
        introduction in vec(any::<u8>(), 0..LONGEST_INTRODUCTION),
    ) {
        let test = TestServer::start();
        let (started, accepted) = join_started_pairing(&test);
        let StartedPairing { account, session, registration } = &started;
        let transcript = transcript_for(account, &session.code, registration);
        let sent = ApprovePairingRequest {
            approval_signature: transcript
                .sign_approval(&account.owner, &introduction)
                .expect("the owner approves"),
            introduction,
            ..approval_for(account, &session.code, registration)
        };
        let path = approve_path(&session.code);
        let approved = block_on(test.post(&account.owner, &path, &sent));
        prop_assert_eq!(approved.status, StatusCode::OK);

        let shown = block_on(read_join_status(&test, accepted.join_id));

        let JoinStatus::Approved {
            account: joined, introduction, approval_signature, ..
        } = shown else {
            return Err(TestCaseError::fail("the join is not approved"));
        };
        prop_assert_eq!(&introduction, &sent.introduction);
        prop_assert_eq!(&approval_signature, &sent.approval_signature);
        prop_assert_eq!(joined.device.grant, Some(sent.grant));
        let verified =
            transcript.verify_approval(&introduction, &approval_signature);
        prop_assert_eq!(verified, Ok(()));
    }

    #[test]
    fn test_approve_pairing_property_another_introduction_is_refused(
        introduction in vec(any::<u8>(), 0..LONGEST_INTRODUCTION),
    ) {
        let test = TestServer::start();
        let (started, _) = join_started_pairing(&test);
        let StartedPairing { account, session, registration } = &started;
        let swapped = ApprovePairingRequest {
            introduction,
            ..approval_for(account, &session.code, registration)
        };
        let path = approve_path(&session.code);

        let refused = block_on(test.post(&account.owner, &path, &swapped));

        prop_assert_eq!(refused.status, StatusCode::CONFLICT);
        prop_assert_eq!(read_state(&test).devices.len(), 1);
    }

    #[test]
    fn test_change_device_role_property_needs_a_matching_approval(
        flaw in any_flaw(),
        role in device_role(),
    ) {
        let test = TestServer::start();
        let (account, before) = pair_named_runner(&test);
        let runner = identity_from_seed(JOINING_SEED);
        let mut wanted = registration_for(&runner, &before.name, role);
        wanted.kind = before.kind;
        let request = ChangeDeviceRoleRequest {
            role,
            grant: flawed_grant(
                flaw, &account.owner, &wanted, next_grant_time(&before),
            ),
        };

        let refused = block_on(send_role_change(
            &test, &account.owner, &before.id, &request,
        ));

        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(refused.error_message(), REFUSED_GRANT);
        prop_assert_eq!(read_device(&test, &before.id), before);
    }

    #[test]
    fn test_change_device_role_property_an_older_approval_is_refused(
        delay_seconds in 0..LONGEST_DELAY_SECONDS,
        role in device_role(),
    ) {
        let test = TestServer::start();
        let (account, before) = pair_named_runner(&test);
        let latest = before.grant.as_ref().map(|grant| grant.granted_at);
        let latest = latest.unwrap_or(DateTime::<Utc>::UNIX_EPOCH);
        let changed = Device { role, ..before.clone() };
        let request = ChangeDeviceRoleRequest {
            role,
            grant: sign_device_grant(
                &account.owner,
                &GrantedDevice::from(&changed),
                latest - TimeDelta::seconds(delay_seconds),
            ),
        };

        let refused = block_on(send_role_change(
            &test, &account.owner, &before.id, &request,
        ));

        prop_assert_eq!(refused.status, StatusCode::CONFLICT);
        prop_assert_eq!(read_device(&test, &before.id), before);
    }

    #[test]
    fn test_list_devices_property_every_listed_device_is_proven(
        roles in vec((device_role(), device_role()), 1..4),
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        let founder = read_device(&test, &account.owner.device_id());
        let mut record = TrustRecord::begin_with(&founder)?;
        for (position, (first_role, later_role)) in roles.iter().enumerate() {
            let seed = FIRST_MEMBER_SEED + u8::try_from(position)?;
            let member = identity_from_seed(seed);
            let paired = block_on(pair_device(
                &test, &account, &member, "member", *first_role,
            ));
            let changed = block_on(change_role(
                &test, &account.owner, &paired.id, *later_role,
            ));
            prop_assert_eq!(changed.status, StatusCode::OK);
        }

        let response = block_on(test.get(&account.owner, DEVICES));
        let listed: Vec<Device> = response.json();
        for device in &listed {
            let Some(grant) = &device.grant else {
                return Err(TestCaseError::fail("a device has no approval"));
            };
            verify_device_grant(grant, &GrantedDevice::from(device))?;
        }

        prop_assert_eq!(listed.len(), roles.len() + 1);
        prop_assert_eq!(record.keep_proven(listed.clone()), listed);
    }
}
