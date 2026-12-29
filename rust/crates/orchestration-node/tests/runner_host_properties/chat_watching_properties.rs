use orchestration_node::live_link_messages::{ClientMessage, RunnerMessage};
use orchestration_node::node_error::NodeError;
use proptest::prelude::*;

use crate::runner_host_properties::chat_watch_desk::open_chat_watch_desk;
use crate::support::test_device::fail;

const CHAT_WATCH_CASES: u32 = 1;
const ADDED_WORKSPACE_PATTERN: &str = "[a-z]{3,12}";
const FIRST_MESSAGE_PATTERN: &str = "[a-z]{1,8}( [a-z]{1,8}){0,3}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHAT_WATCH_CASES))]

    #[test]
    fn test_authorize_watcher_property_a_chat_opens_in_all_its_workspaces(
        added_workspace_name in ADDED_WORKSPACE_PATTERN,
        first_message in FIRST_MESSAGE_PATTERN,
    ) {
        let desk = open_chat_watch_desk(&added_workspace_name, &first_message)
            .map_err(fail)?;

        let task_answer =
            desk.ask_to_watch(desk.task_run_id).map_err(fail)?;
        let outsider_answer =
            desk.ask_to_watch(desk.chat_run_id).map_err(fail)?;
        desk.add_tablet_to_every_workspace().map_err(fail)?;
        let member_answer =
            desk.ask_to_watch(desk.chat_run_id).map_err(fail)?;
        let watching = ClientMessage::Watch {
            run_id: desk.chat_run_id,
        };
        let added_workspace_id = &desk.added_workspace["id"];
        let last_word = desk
            .hear_last_word_after(&watching, || {
                desk.remove_tablet_from(added_workspace_id)
            })
            .map_err(fail)?;

        let refused = RunnerMessage::Refused {
            reason: NodeError::UntrustedPeer.to_string(),
        };
        prop_assert_eq!(task_answer, RunnerMessage::Accepted);
        prop_assert_eq!(&outsider_answer, &refused);
        prop_assert_eq!(member_answer, RunnerMessage::Accepted);
        prop_assert_eq!(&last_word, &refused);
    }
}
