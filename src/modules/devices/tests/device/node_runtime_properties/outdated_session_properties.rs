use agon_modules::devices::{DeviceSession, NodeError};
use proptest::prelude::*;

use crate::support::changing_group::{
    CLIENT_ROLE, ChangingGroup, RUNNER_ROLE,
};
use crate::support::node_access_properties::access_node::open_node;
use crate::support::property_failure::fail;
use crate::support::runner_access::test_runtime;

const SESSION_CASES: u32 = 2;
const MOST_CHANGES: usize = 3;
const UNREAD_KEY_STATUS: u16 = 428;

fn is_refused_as_outdated(session: &DeviceSession) -> Result<bool, String> {
    match test_runtime()?.block_on(session.list_projects()) {
        Ok(_) => Ok(false),
        Err(NodeError::ServerRejected { status, .. })
            if status == UNREAD_KEY_STATUS =>
        {
            Ok(true)
        }
        Err(problem) => Err(problem.to_string()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SESSION_CASES))]

    #[test]
    fn test_open_session_property_one_from_before_a_key_change_does_nothing(
        leaves_as_runner in proptest::collection::vec(
            any::<bool>(),
            1..=MOST_CHANGES,
        ),
    ) {
        let mut group = ChangingGroup::start().map_err(fail)?;
        for is_runner in &leaves_as_runner {
            let role = if *is_runner { RUNNER_ROLE } else { CLIENT_ROLE };
            group.join(role).map_err(fail)?;
        }
        let owner_folder = &group.prepared.device.data_directory;
        let owner = open_node(owner_folder).map_err(fail)?;

        let mut earlier_sessions = Vec::new();
        for _ in &leaves_as_runner {
            let session = owner.open_session().map_err(fail)?;
            prop_assert_eq!(is_refused_as_outdated(&session), Ok(false));
            earlier_sessions.push(session);
            group.revoke(0).map_err(fail)?;
            group.write().map_err(fail)?;
        }
        let latest_session = owner.open_session().map_err(fail)?;

        for session in &earlier_sessions {
            prop_assert_eq!(is_refused_as_outdated(session), Ok(true));
        }
        prop_assert_eq!(is_refused_as_outdated(&latest_session), Ok(false));
    }
}
