use orchestration_node::node_configuration::PeerRelayChoice;
use proptest::prelude::*;
use serde_json::Value;

use crate::pairing_desk::{
    LocalAppServer, PUBLISH_CASES, RuntimeDevice, cancel_pairing, fail,
    pairing_actions, read_reply_problem, read_status_problem,
};
use crate::pairing_sequences::observe_pairing_actions;
use crate::served_device::{ServedDevice, observe_served_device};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PUBLISH_CASES))]

    #[test]
    fn test_announce_code_property_a_local_only_reply_names_no_problem(
        actions in pairing_actions(),
    ) {
        let observations =
            observe_served_device(PeerRelayChoice::Disabled, &actions)?;

        for observation in &observations {
            if let Some(session) = &observation.started_session {
                prop_assert_eq!(read_reply_problem(session), Ok(Value::Null));
            }
        }
    }

    #[test]
    fn test_withdraw_announced_code_property_local_only_records_no_problem(
        actions in pairing_actions(),
    ) {
        let observations =
            observe_served_device(PeerRelayChoice::Disabled, &actions)?;

        for observation in &observations {
            prop_assert_eq!(
                &observation.status_problem_after,
                &Value::Null,
                "{:?}",
                observation
            );
        }
    }

    #[test]
    fn test_announce_code_property_a_new_code_never_shows_an_old_reason(
        actions in pairing_actions(),
    ) {
        let served = ServedDevice::open(PeerRelayChoice::Disabled)?;
        let first_session = served.start_session()?;
        cancel_pairing(&served.device, &first_session).map_err(fail)?;
        observe_pairing_actions(&served.device, &actions).map_err(fail)?;

        let newest_session = served.start_session()?;
        let status_problem = read_status_problem(&served.device);

        prop_assert_eq!(read_reply_problem(&newest_session), Ok(Value::Null));
        prop_assert_eq!(status_problem, Ok(Value::Null));
    }

    #[test]
    fn test_start_pairing_property_a_local_network_device_reports_no_problem(
        actions in pairing_actions(),
    ) {
        let server = LocalAppServer::start().map_err(fail)?;
        let device =
            RuntimeDevice::start_local_only_with_account(&server)
                .map_err(fail)?;

        let observations =
            observe_pairing_actions(&device, &actions).map_err(fail)?;

        for observation in &observations {
            if let Some(session) = &observation.started_session {
                prop_assert_eq!(read_reply_problem(session), Ok(Value::Null));
            }
            prop_assert_eq!(&observation.status_problem_after, &Value::Null);
        }
    }
}
