use agon_modules::tasks::TaskStart;
use agon_shared::scope::Scope;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::list_task_ids;
use crate::support::server_properties::device_place_fixtures::remove_from_workspace;
use crate::support::server_properties::fixtures::{save_task, workspace_task};
use crate::support::server_properties::foreign_address_properties::{
    announce_runner, switch_runner,
};
use crate::support::server_properties::library_access_fixtures::{
    Library, LibraryIds, list_library, save_library,
};
use crate::support::server_properties::library_fixtures::switch_rule_off;
use crate::support::server_properties::placed_account::{
    FOUNDER, MOST_WORKSPACES, PlacedAccount, any_memberships,
    is_in_every_used_workspace, leave_unmarked_places, open_placed_account,
};
use crate::support::server_properties::test_client::{TestServer, block_on};
use agon_modules::devices::AUDIT;

const EMPTY_WORKSPACE_CASES: u32 = 8;
const CHAT_PLACE: usize = 0;
const NOTHING: LibraryIds = LibraryIds {
    skills: Vec::new(),
    rules: Vec::new(),
    workflows: Vec::new(),
};

fn list_ids_of(library: &Library) -> LibraryIds {
    LibraryIds {
        skills: vec![library.skill.id],
        rules: vec![library.rule.id],
        workflows: vec![library.workflow.id],
    }
}

async fn save_library_for_all(
    memberships: &[Vec<bool>],
) -> (TestServer, PlacedAccount, Library) {
    let test = TestServer::start();
    let placed = open_placed_account(&test, memberships).await;
    let founder = &placed.devices[FOUNDER];
    let library = save_library(&test, founder, &Scope::everywhere()).await;
    let test = leave_unmarked_places(&test, &placed, memberships);
    (test, placed, library)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EMPTY_WORKSPACE_CASES))]

    #[test]
    fn test_reaches_workspaces_property_items_for_all_need_a_workspace(
        memberships in any_memberships(),
    ) {
        let (library, seen) = block_on(async {
            let (test, placed, library) =
                save_library_for_all(&memberships).await;
            let mut seen = Vec::new();
            for device in &placed.devices {
                seen.push(list_library(&test, device).await);
            }
            (library, seen)
        });

        for (places, seen_ids) in memberships.iter().zip(seen) {
            let expected_ids = if places.contains(&true) {
                list_ids_of(&library)
            } else {
                NOTHING
            };
            prop_assert_eq!(seen_ids, expected_ids);
        }
    }

    #[test]
    fn test_list_used_workspaces_property_an_empty_one_blocks_nobody(
        memberships in any_memberships(),
    ) {
        let statuses = block_on(async {
            let (test, placed, library) =
                save_library_for_all(&memberships).await;
            let mut statuses = Vec::new();
            for device in &placed.devices {
                let audit = test.get(&device.owner, AUDIT).await.status;
                let rule_id = library.rule.id;
                let rule = switch_rule_off(&test, device, rule_id).await;
                statuses.push([audit, rule]);
            }
            statuses
        });

        for (device, answered) in statuses.into_iter().enumerate() {
            let is_allowed = is_in_every_used_workspace(&memberships, device);
            let expected = if is_allowed {
                StatusCode::OK
            } else {
                StatusCode::FORBIDDEN
            };
            prop_assert_eq!(answered, [expected; 2]);
        }
    }

    #[test]
    fn test_require_whole_account_property_a_device_of_no_workspace_is_refused(
        workspace_count in 1..=MOST_WORKSPACES,
    ) {
        let memberships = [vec![false; workspace_count]];
        let answered = block_on(async {
            let test = TestServer::start();
            let placed = open_placed_account(&test, &memberships).await;
            let test = leave_unmarked_places(&test, &placed, &memberships);
            test.get(&placed.devices[FOUNDER].owner, AUDIT).await.status
        });

        prop_assert_eq!(answered, StatusCode::FORBIDDEN);
    }

    #[test]
    fn test_require_device_access_property_a_device_of_no_workspace_is_guarded(
        memberships in any_memberships(),
    ) {
        let statuses = block_on(async {
            let test = TestServer::start();
            let placed = open_placed_account(&test, &memberships).await;
            let runner_id = announce_runner(&test, &placed).await;
            let founder = &placed.devices[FOUNDER];
            let home_id = founder.workspace_id;
            remove_from_workspace(&test, founder, home_id, &runner_id).await;
            let test = leave_unmarked_places(&test, &placed, &memberships);
            let mut statuses = Vec::new();
            for device in &placed.devices {
                let owner = &device.owner;
                let answer = switch_runner(&test, owner, &runner_id, false);
                statuses.push(answer.await.status);
            }
            statuses
        });

        for (device, answered) in statuses.into_iter().enumerate() {
            let is_allowed = device == FOUNDER
                || is_in_every_used_workspace(&memberships, device);
            let expected = if is_allowed {
                StatusCode::OK
            } else {
                StatusCode::FORBIDDEN
            };
            prop_assert_eq!(answered, expected);
        }
    }

    #[test]
    fn test_require_chat_access_property_an_empty_workspace_hides_no_chat(
        memberships in any_memberships(),
    ) {
        let (chat_id, seen) = block_on(async {
            let test = TestServer::start();
            let placed = open_placed_account(&test, &memberships).await;
            let founder = &placed.devices[FOUNDER];
            let chat = workspace_task(placed.workspace_ids[CHAT_PLACE]);
            let chat_id = chat.id;
            save_task(&test, founder, chat, TaskStart::Later).await;
            let test = leave_unmarked_places(&test, &placed, &memberships);
            let mut seen = Vec::new();
            for device in &placed.devices {
                seen.push(list_task_ids(&test, device).await);
            }
            (chat_id, seen)
        });

        for (device, task_ids) in seen.into_iter().enumerate() {
            let is_expected = memberships[device][CHAT_PLACE]
                && is_in_every_used_workspace(&memberships, device);
            prop_assert_eq!(task_ids.contains(&chat_id), is_expected);
        }
    }
}
