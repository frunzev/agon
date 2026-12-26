use std::time::{Duration, Instant};

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::node_leftover_properties::slow_board::check_on_silent_desk;
use crate::rendezvous_pairing_properties::approver_desk::start_pairing;
use crate::rendezvous_pairing_properties::board_failure_checks::read_reply_problem;
use crate::rendezvous_pairing_properties::command_device::CommandDevice;
use crate::support::test_device::fail;

const LIMIT_CASES: u32 = 1;
const SHORTEST_FAIR_WAIT: Duration = Duration::from_secs(1);

#[test]
fn test_publish_within_limit_property_a_silent_code_is_never_withdrawn() {
    check_on_silent_desk(
        LIMIT_CASES,
        &any::<bool>(),
        |silent, is_rejected| {
            let session =
                start_pairing(&silent.desk.approver).map_err(fail)?;
            let tunnels_before =
                silent.proxy.count_board_tunnels().map_err(fail)?;
            let command_name = if is_rejected {
                "reject_pairing"
            } else {
                "cancel_pairing"
            };
            let ending =
                json!({ "command": command_name, "code": session["code"] });

            let started_at = Instant::now();
            let ended = silent.desk.approver.run(&ending);
            let waited = started_at.elapsed();
            let tunnels_after =
                silent.proxy.count_board_tunnels().map_err(fail)?;

            prop_assert_eq!(ended, Ok(Value::Null));
            prop_assert_eq!(tunnels_after, tunnels_before);
            prop_assert!(waited < SHORTEST_FAIR_WAIT, "{:?}", waited);
            Ok(())
        },
    );
}

#[test]
fn test_describe_silent_board_property_the_status_names_the_newest() {
    check_on_silent_desk(
        LIMIT_CASES,
        &any::<bool>(),
        |silent, cancels_the_code| {
            let session =
                start_pairing(&silent.desk.approver).map_err(fail)?;
            if cancels_the_code {
                let code = &session["code"];
                let cancelling =
                    json!({ "command": "cancel_pairing", "code": code });
                silent.desk.approver.run(&cancelling).map_err(fail)?;
            }
            let status_command = json!({ "command": "status" });
            let status =
                silent.desk.approver.run(&status_command).map_err(fail)?;

            let shown = &status["rendezvous_problem"];
            if cancels_the_code {
                prop_assert_eq!(shown, &Value::Null);
            } else {
                prop_assert_eq!(shown, &json!(read_reply_problem(&session)));
            }
            Ok(())
        },
    );
}
