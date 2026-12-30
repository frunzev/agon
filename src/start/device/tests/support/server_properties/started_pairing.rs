use agon_modules::devices::{
    DeviceRegistration, DeviceRole, JoinAccepted, PairingSessionCreated,
};

use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, registration_for,
};
use crate::support::server_properties::pairing_fixtures::{
    APPROVER_NONCE, join_session, reveal_approver_nonce, start_pairing,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

pub const JOINING_SEED: u8 = 4;
pub const JOINING_NAME: &str = "mac-mini";

pub struct StartedPairing {
    pub account: Account,
    pub session: PairingSessionCreated,
    pub registration: DeviceRegistration,
}

pub fn joining_registration() -> DeviceRegistration {
    let joining = identity_from_seed(JOINING_SEED);
    registration_for(&joining, JOINING_NAME, DeviceRole::Runner)
}

pub async fn start_runner_pairing(test: &TestServer) -> StartedPairing {
    let account = create_account(test).await;
    let session = start_pairing(test, &account).await;
    StartedPairing {
        account,
        session,
        registration: joining_registration(),
    }
}

pub fn join_started_pairing(
    test: &TestServer,
) -> (StartedPairing, JoinAccepted) {
    let started = block_on(start_runner_pairing(test));
    let accepted = block_on(join_and_reveal(
        test,
        &started.account,
        &started.session.code,
        started.registration.clone(),
    ));
    (started, accepted)
}

pub async fn join_and_reveal(
    test: &TestServer,
    account: &Account,
    code: &str,
    registration: DeviceRegistration,
) -> JoinAccepted {
    let accepted = join_session(test, code, registration).await;
    reveal_approver_nonce(test, account, code, &APPROVER_NONCE).await;
    accepted
}
