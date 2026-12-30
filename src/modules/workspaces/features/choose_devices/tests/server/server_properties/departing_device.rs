use agon_modules::devices::{DeviceRole, fingerprint_machine};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::workspace_path;
use crate::support::server_properties::device_place_fixtures::remove_from_workspace;
use crate::support::server_properties::device_role_fixtures::pair_registration;
use crate::support::server_properties::fixtures::{
    identity_from_seed, registration_for,
};
use crate::support::server_properties::placed_account::{
    FOUNDER, PlacedAccount,
};
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::test_client::TestServer;

const LEAVER_SEED: u8 = 120;
const REINSTALLED_SEED: u8 = 121;
const MACHINE_NAME: &str = "made-up-machine";

#[derive(Clone, Copy, Debug)]
pub enum Departure {
    Revoked,
    TakenOut,
    LeftByItself,
    PairedAgain,
}

pub fn any_departure() -> impl Strategy<Value = Departure> {
    prop_oneof![
        Just(Departure::Revoked),
        Just(Departure::TakenOut),
        Just(Departure::LeftByItself),
        Just(Departure::PairedAgain),
    ]
}

pub async fn let_leaver_go(
    test: &TestServer,
    placed: &PlacedAccount,
    departure: Departure,
) {
    let founder = &placed.devices[FOUNDER];
    let leaver = identity_from_seed(LEAVER_SEED);
    let leaver_id = leaver.device_id();
    let fingerprint = fingerprint_machine(MACHINE_NAME);
    let mut registration =
        registration_for(&leaver, "leaver", DeviceRole::Client);
    registration.machine_fingerprint = Some(fingerprint.clone());
    let paired = pair_registration(test, founder, &registration).await;
    assert!(paired.status.is_success(), "{paired:?}");

    match departure {
        Departure::Revoked => revoke(test, founder, LEAVER_SEED).await,
        Departure::TakenOut => {
            let workspace_id = founder.workspace_id;
            let removed =
                remove_from_workspace(test, founder, workspace_id, &leaver_id)
                    .await;
            assert_eq!(removed, StatusCode::NO_CONTENT);
        }
        Departure::LeftByItself => {
            let workspace = workspace_path(founder.workspace_id);
            let path = format!("{workspace}/devices/{}", leaver_id.0);
            let left = test.delete(&leaver, &path).await;
            assert_eq!(left.status, StatusCode::NO_CONTENT, "{left:?}");
        }
        Departure::PairedAgain => {
            test.clock.advance(TimeDelta::hours(1));
            let reinstalled = identity_from_seed(REINSTALLED_SEED);
            let mut registration =
                registration_for(&reinstalled, "leaver", DeviceRole::Client);
            registration.machine_fingerprint = Some(fingerprint);
            let paired = pair_registration(test, founder, &registration).await;
            assert!(paired.status.is_success(), "{paired:?}");
        }
    }
}
