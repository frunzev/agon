use proptest::prelude::*;
use serde_json::json;

use crate::support::command_handler_properties::handler_desk::{
    count_requests_to, read_own_device_id, read_problem, shared_workspace,
};
use crate::support::json_text::read_text;
use crate::support::pairing_steps::{join_with_code, start_pairing};
use crate::support::property_failure::fail;

const REFUSAL_CASES: u32 = 2;
const ACCEPTING_COMMANDS: [&str; 2] = ["pause_runner", "resume_runner"];
const UNSAFE_DEVICE_PATTERN: &str = "[a-z0-9]{0,8}[/?#%. ][a-z0-9]{0,8}";
const UNSAFE_PROBLEM_END: &str = "cannot be used inside a route";
const RUNNERS_PATH: &str = "/runners";
const PUT_METHOD: &str = "PUT";
const ACCOUNT_EXISTS: &str = "this device already has an account";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_set_accepting_runs_property_an_unsafe_device_is_never_sent(
        command_name in prop::sample::select(ACCEPTING_COMMANDS.to_vec()),
        device_id in UNSAFE_DEVICE_PATTERN,
    ) {
        let prepared = shared_workspace()?;
        let server = &prepared.server;
        let sent_before = count_requests_to(server, PUT_METHOD, RUNNERS_PATH);

        let refused = prepared.device.run(&json!({
            "command": command_name,
            "device_id": device_id,
        }));

        let problem = read_problem(refused);
        prop_assert!(problem.ends_with(UNSAFE_PROBLEM_END), "{}", problem);
        let sent_after = count_requests_to(server, PUT_METHOD, RUNNERS_PATH);
        prop_assert_eq!(sent_after, sent_before);
    }

    #[test]
    fn test_join_with_code_property_a_device_with_an_account_stays_in_it(
        _seed in any::<u8>(),
    ) {
        let prepared = shared_workspace()?;
        let device = &prepared.device;
        let device_id_before = read_own_device_id(device).map_err(fail)?;
        let session = start_pairing(prepared).map_err(fail)?;
        let code = read_text(&session, "/display_code").map_err(fail)?;

        let refused = join_with_code(prepared, device, &code);

        prop_assert_eq!(read_problem(refused), ACCOUNT_EXISTS);
        let status = device.run(&json!({ "command": "status" }))
            .map_err(fail)?;
        prop_assert_eq!(&status["device_id"], &json!(device_id_before));
        prop_assert!(status["pending_join"].is_null(), "{}", status);
    }
}
