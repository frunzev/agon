use agon_modules::devices::IdentityStoreError;
use proptest::prelude::*;

use crate::device::identity_store_properties::keychain_problems::{
    InjectedProblem, read_keychain_message,
};
use crate::device::identity_store_properties::store_contract::{
    StoreSnapshot, fill_every_secret,
};
use crate::device::identity_store_properties::store_desk::{
    KeychainDesk, SecretKind, TEST_SERVICE_NAME, open_keychain_desk,
};

pub fn open_filled_desk_failing_next_call(
    secrets: &StoreSnapshot,
    failing_kind: SecretKind,
    problem: &InjectedProblem,
) -> Result<KeychainDesk, TestCaseError> {
    let desk = open_keychain_desk(TEST_SERVICE_NAME)?;
    fill_every_secret(&desk.store, secrets)?;
    desk.fail_next_call(failing_kind, problem.to_keychain_error())?;
    Ok(desk)
}

pub fn check_injected_problem_is_reported<Outcome>(
    outcome: &Result<Outcome, IdentityStoreError>,
    problem: &InjectedProblem,
) -> Result<(), TestCaseError> {
    let message = outcome
        .as_ref()
        .err()
        .and_then(read_keychain_message)
        .map(str::to_owned);

    let expected = problem.to_keychain_error().to_string();
    prop_assert_eq!(message, Some(expected));
    Ok(())
}
