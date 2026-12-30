mod support;

use std::sync::OnceLock;

use orchestration_ffi::orchestration_start;
use proptest::prelude::*;
use serde_json::json;
use tempfile::TempDir;

use support::replies::{handle_bytes, is_defined_reply, take_reply};
use support::starting::start_with;

const LONGEST_FUZZ_INPUT: usize = 400;

static STARTED_NODE: OnceLock<Result<TempDir, String>> = OnceLock::new();

fn start_node() -> Result<TempDir, String> {
    let data_directory = TempDir::new().map_err(|error| error.to_string())?;
    let reply = start_with(&json!({
        "data_directory": data_directory.path(),
        "machine_identity": { "named": data_directory.path() },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
    }));
    if reply.get("ok").is_none() {
        return Err(format!("the node did not start: {reply}"));
    }
    Ok(data_directory)
}

fn ensure_started() -> Result<(), TestCaseError> {
    let started = STARTED_NODE.get_or_init(start_node);
    started
        .as_ref()
        .map(|_| ())
        .map_err(|message| TestCaseError::fail(message.clone()))
}

fn nonzero_bytes_strategy() -> impl Strategy<Value = Vec<u8>> {
    proptest::collection::vec(1_u8..=255, 0..LONGEST_FUZZ_INPUT)
}

proptest! {
    #[test]
    fn test_orchestration_handle_command_property_arbitrary_bytes_never_crash(
        command_bytes in nonzero_bytes_strategy(),
    ) {
        ensure_started()?;

        let reply = handle_bytes(&command_bytes);

        prop_assert!(is_defined_reply(&reply));
    }

    #[test]
    fn test_orchestration_start_property_arbitrary_bytes_never_crash(
        configuration_bytes in nonzero_bytes_strategy(),
    ) {
        let Ok(configuration_text) =
            std::ffi::CString::new(configuration_bytes)
        else {
            return Err(TestCaseError::fail("bytes contain no zero"));
        };

        let reply = take_reply(unsafe {
            orchestration_start(configuration_text.as_ptr())
        });

        prop_assert!(reply["error"].is_string());
    }
}
