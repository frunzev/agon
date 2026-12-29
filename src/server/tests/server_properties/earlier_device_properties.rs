use agon_modules::workspaces::WORKSPACES;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use orchestration_api::accounts::{
    ChangeDeviceRoleRequest, PAIR_AGAIN_REFUSAL,
};
use orchestration_api::routes::DEVICES;
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::device_grant::GrantedDevice;
use orchestration_security::device_grants::sign_device_grant;
use orchestration_server::StoredState;
use proptest::prelude::*;

use crate::device_role_fixtures::{device_role, send_role_change};
use crate::fixtures::{
    Account, create_account, identity_from_seed, pair_device,
};
use crate::saved_state::{read_state, restart_after_change};
use crate::test_client::{TestServer, block_on};

const EARLIER_CASES: u32 = 12;
const MEMBER_SEED: u8 = 90;
const NEWCOMER_SEED: u8 = 91;
const READ_ROUTES: [&str; 2] = [DEVICES, WORKSPACES];

struct EarlierAccount {
    test: TestServer,
    account: Account,
    member: DeviceIdentity,
}

fn forget_grants(state: &mut StoredState) {
    for device in state.devices.values_mut() {
        device.grant = None;
        device.workspace_proofs.clear();
    }
}

fn start_earlier_account(member_role: DeviceRole) -> EarlierAccount {
    let test = TestServer::start();
    let member = identity_from_seed(MEMBER_SEED);
    let account = block_on(async {
        let account = create_account(&test).await;
        pair_device(&test, &account, &member, "member", member_role).await;
        account
    });
    EarlierAccount {
        test: restart_after_change(&test, forget_grants),
        account,
        member,
    }
}

fn renewal_for(
    renewing: &DeviceIdentity,
    device: &Device,
    now: DateTime<Utc>,
) -> ChangeDeviceRoleRequest {
    let granted_device = GrantedDevice::from(device);
    ChangeDeviceRoleRequest {
        role: device.role,
        grant: sign_device_grant(renewing, &granted_device, now),
    }
}

fn read_device(test: &TestServer, device_id: &DeviceId) -> Device {
    read_state(test).devices[device_id].clone()
}

fn renew_founder(earlier: &EarlierAccount) -> StatusCode {
    let owner = &earlier.account.owner;
    let founder = read_device(&earlier.test, &owner.device_id());
    let request = renewal_for(owner, &founder, earlier.test.now());
    let sending =
        send_role_change(&earlier.test, owner, &founder.id, &request);
    block_on(sending).status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EARLIER_CASES))]

    #[test]
    fn test_find_trusted_device_property_an_earlier_member_is_refused(
        member_role in device_role(),
        attempt_count in 1_usize..4,
    ) {
        let earlier = start_earlier_account(member_role);
        let state_before = read_state(&earlier.test);

        for _ in 0..attempt_count {
            for route in READ_ROUTES {
                let refused =
                    block_on(earlier.test.get(&earlier.member, route));
                prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
                prop_assert_eq!(refused.error_message(), PAIR_AGAIN_REFUSAL);
            }
        }

        prop_assert_eq!(read_state(&earlier.test), state_before);
    }

    #[test]
    fn test_find_trusted_device_property_the_founder_can_renew_itself(
        member_role in device_role(),
    ) {
        let earlier = start_earlier_account(member_role);
        let owner = &earlier.account.owner;

        let before = block_on(earlier.test.get(owner, DEVICES));
        let renewed = renew_founder(&earlier);
        let after = block_on(earlier.test.get(owner, DEVICES));

        prop_assert_eq!(before.status, StatusCode::OK);
        prop_assert_eq!(renewed, StatusCode::OK);
        prop_assert_eq!(after.status, StatusCode::OK);
        let founder = read_device(&earlier.test, &owner.device_id());
        prop_assert!(founder.grant.is_some());
    }

    #[test]
    fn test_find_trusted_device_property_renewing_lets_nobody_else_in(
        member_role in device_role(),
    ) {
        let earlier = start_earlier_account(member_role);

        renew_founder(&earlier);
        let member_id = earlier.member.device_id();
        let member = read_device(&earlier.test, &member_id);
        let own_renewal =
            renewal_for(&earlier.member, &member, earlier.test.now());
        let refused = block_on(send_role_change(
            &earlier.test, &earlier.member, &member_id, &own_renewal,
        ));

        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(refused.error_message(), PAIR_AGAIN_REFUSAL);
        let kept = read_device(&earlier.test, &member_id);
        prop_assert_eq!(kept.grant, None);
    }

    #[test]
    fn test_find_trusted_device_property_newly_paired_devices_get_in(
        member_role in device_role(),
        newcomer_role in device_role(),
    ) {
        let earlier = start_earlier_account(member_role);
        renew_founder(&earlier);
        let newcomer = identity_from_seed(NEWCOMER_SEED);

        block_on(pair_device(
            &earlier.test,
            &earlier.account,
            &newcomer,
            "newcomer",
            newcomer_role,
        ));
        let admitted = block_on(earlier.test.get(&newcomer, DEVICES));
        let refused = block_on(earlier.test.get(&earlier.member, DEVICES));

        prop_assert_eq!(admitted.status, StatusCode::OK);
        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
}
