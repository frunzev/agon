use proptest::prelude::*;
use serde_json::json;

use crate::pair_device::device::local_join_attempt_properties::silent_server::SilentServers;
use crate::support::code_join_retries::ask_until_a_server_answers;
use crate::support::hosting_steps::start_hosting_device;
use crate::support::json_text::read_text;
use crate::support::pairing_steps::join_on_local_network;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const JOIN_CASES: u32 = 1;
const MOST_SILENT_SERVERS: usize = 8;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: JOIN_CASES,
        max_shrink_iters: 0,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_join_server_on_local_network_property_silence_hides_no_server(
        silent_count in 1..=MOST_SILENT_SERVERS,
    ) {
        let _silent_servers =
            SilentServers::start(silent_count).map_err(fail)?;
        let hosting = start_hosting_device().map_err(fail)?;
        let joining = TestDevice::start().map_err(fail)?;
        let session = hosting
            .device
            .run(&json!({ "command": "start_pairing" }))
            .map_err(fail)?;
        let code = read_text(&session, "/display_code").map_err(fail)?;

        let joined = ask_until_a_server_answers(|| {
            join_on_local_network(&joining, &code)
        });

        let joined = joined.map_err(fail)?;
        prop_assert_eq!(&joined["display_code"], &json!(code));
    }
}
