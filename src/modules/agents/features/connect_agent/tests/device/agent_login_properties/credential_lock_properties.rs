use std::sync::Arc;
use std::thread;

use agon_modules::agents::{AgentCredential, AgentCredentials};
use proptest::prelude::*;

use crate::connect_agent::device::agent_login_properties::credential_folders::open_credentials;
use crate::connect_agent::device::agent_login_properties::kept_credentials::keep_in_new_folder;
use crate::connect_agent::device::agent_login_properties::secret_rules::any_credential;
use crate::support::error_description::describe;
use crate::support::property_failure::fail;

const LOCK_CASES: u32 = 2;
const MAXIMUM_FORGETTERS: usize = 5;
const READS_PER_READER: usize = 20;

fn read_repeatedly(
    credentials: &AgentCredentials,
) -> Vec<Option<AgentCredential>> {
    let mut readings = Vec::new();
    for _ in 0..READS_PER_READER {
        readings.push(credentials.current());
    }
    readings
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOCK_CASES))]

    #[test]
    fn test_lock_current_property_racing_readers_see_it_whole_or_gone(
        credential in any_credential(),
        forgetters in 1..MAXIMUM_FORGETTERS,
    ) {
        let kept = keep_in_new_folder(credential.clone())?;
        let credentials = Arc::new(kept.credentials);
        let shared = Arc::clone(&credentials);
        let reader = thread::spawn(move || read_repeatedly(&shared));
        let mut writers = Vec::new();
        for _ in 0..forgetters {
            let shared = Arc::clone(&credentials);
            writers.push(thread::spawn(move || {
                shared.forget().map_err(describe)
            }));
        }

        for writer in writers {
            let forgotten = writer
                .join()
                .map_err(|_| TestCaseError::fail("a writer panicked"))?;
            forgotten.map_err(fail)?;
        }
        let readings = reader
            .join()
            .map_err(|_| TestCaseError::fail("a reader panicked"))?;

        for reading in readings.into_iter().flatten() {
            prop_assert_eq!(&reading, &credential);
        }
        prop_assert_eq!(credentials.current(), None);
        let reopened = open_credentials(&kept.folder.path)?;
        prop_assert_eq!(reopened.current(), None);
    }
}
