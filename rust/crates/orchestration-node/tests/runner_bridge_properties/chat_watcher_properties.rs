use orchestration_core::device::Device;
use orchestration_node::runner_bridge::may_watch_chat;
use proptest::prelude::*;

use crate::runner_bridge_properties::placed_devices::{
    build_client_in, workspace_numbers,
};

const STARTER_SEED: u8 = 201;
const WATCHER_SEED: u8 = 202;
const BYSTANDER_SEED: u8 = 203;

proptest! {
    #[test]
    fn test_may_watch_chat_property_needs_every_workspace_of_the_chat(
        starter_numbers in workspace_numbers(),
        watcher_numbers in workspace_numbers(),
        bystander_numbers in workspace_numbers(),
        is_starter_removed in any::<bool>(),
    ) {
        let starter = Device {
            revoked: is_starter_removed,
            ..build_client_in(&starter_numbers, STARTER_SEED)?
        };
        let watcher = build_client_in(&watcher_numbers, WATCHER_SEED)?;
        let bystander = build_client_in(&bystander_numbers, BYSTANDER_SEED)?;
        let starter_id = starter.id.clone();
        let watcher_id = watcher.id.clone();
        let devices = [bystander, starter, watcher];

        let may_watch = may_watch_chat(&devices, &starter_id, &watcher_id);

        let mut chat_numbers = starter_numbers;
        if is_starter_removed || chat_numbers.is_empty() {
            chat_numbers.extend(bystander_numbers);
        }
        let is_in_whole_chat = chat_numbers.is_subset(&watcher_numbers);
        prop_assert_eq!(may_watch, is_in_whole_chat);
    }

    #[test]
    fn test_may_watch_chat_property_a_device_of_no_account_is_refused(
        starter_numbers in workspace_numbers(),
    ) {
        let starter = build_client_in(&starter_numbers, STARTER_SEED)?;
        let stranger = build_client_in(&starter_numbers, WATCHER_SEED)?;
        let starter_id = starter.id.clone();

        let may_watch = may_watch_chat(&[starter], &starter_id, &stranger.id);

        prop_assert!(!may_watch);
    }
}
