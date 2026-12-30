use agon_modules::tasks::{
    SaveTaskRequest, TASKS, Task, TaskPlace, TaskStart, UpdateTaskRequest,
};
use agon_modules::workflows::SaveWorkflowRequest;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::{
    nightly_schedule, task_path,
};
use crate::support::server_properties::fixtures::{save_task, workspace_task};
use crate::support::server_properties::library_access_fixtures::{
    OTHER_NAME, aim_library, any_placed_scope_pick, any_scope_pick,
    build_scope, open_places, sample_library, save_library, without_projects,
};
use crate::support::server_properties::library_attempts::{
    KINDS, WORKFLOW, expect_attempt, expect_attempts, list_paths_of_items,
    list_paths_of_kinds, only_for, refused_with, send_attempt, send_library,
    workflow_path,
};
use crate::support::server_properties::outsider_access_properties::start_neighbours;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::create_signed_workflow;

const CREATION_CASES: u32 = 12;
const CREATED: [StatusCode; KINDS] =
    [StatusCode::OK, StatusCode::OK, StatusCode::CREATED];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CREATION_CASES))]

    #[test]
    fn test_save_library_property_an_outsider_saves_only_for_its_own(
        pick in any_scope_pick(),
        is_known in any::<bool>(),
    ) {
        let test = TestServer::start();
        let attempts = block_on(async {
            let (neighbours, places) = open_places(&test).await;
            let outsider = &neighbours.outsider;
            let library = if is_known {
                let own = only_for(outsider.workspace_id);
                save_library(&test, outsider, &own).await
            } else {
                sample_library()
            };
            let aimed = aim_library(&library, &build_scope(pick, &places));
            let paths = list_paths_of_kinds();
            let sender = &outsider.owner;
            send_library(&test, sender, Method::POST, paths, &aimed).await
        });

        let mut expected = expect_attempts(pick, CREATED);
        if is_known {
            expected[WORKFLOW] = refused_with(StatusCode::CONFLICT);
        }
        prop_assert_eq!(attempts, expected);
    }

    #[test]
    fn test_update_library_property_an_outsider_moves_nothing_elsewhere(
        pick in any_scope_pick(),
    ) {
        let test = TestServer::start();
        let attempts = block_on(async {
            let (neighbours, places) = open_places(&test).await;
            let outsider = &neighbours.outsider;
            let own = only_for(outsider.workspace_id);
            let library = save_library(&test, outsider, &own).await;
            let moved = aim_library(&library, &build_scope(pick, &places));
            let paths = list_paths_of_items(&library);
            let sender = &outsider.owner;
            send_library(&test, sender, Method::PUT, paths, &moved).await
        });

        let expected = expect_attempts(pick, [StatusCode::OK; KINDS]);
        prop_assert_eq!(attempts, expected);
    }

    #[test]
    fn test_discard_workflow_change_property_an_outsider_moves_nothing_back(
        pick in any_placed_scope_pick(),
    ) {
        let test = TestServer::start();
        let (attempt, by_owner) = block_on(async {
            let (neighbours, places) = open_places(&test).await;
            let owner = &neighbours.owner;
            let signed =
                aim_library(&sample_library(), &build_scope(pick, &places));
            let workflow = signed.workflow.clone();
            create_signed_workflow(&test, owner, workflow).await;
            let own = only_for(owner.workspace_id);
            let request = SaveWorkflowRequest {
                workflow: aim_library(&signed, &own).workflow,
            };
            let path = workflow_path(&signed);
            let moved = test.put(&owner.owner, &path, &request).await;
            assert_eq!(moved.status, StatusCode::OK);

            let path = format!("{path}/discard");
            let sender = &neighbours.outsider.owner;
            let (method, body) = (Method::POST, Vec::new());
            let attempt =
                send_attempt(&test, sender, method, &path, body).await;
            let by_owner = test.post_empty(&owner.owner, &path).await;
            (attempt, by_owner.status)
        });

        let expected = expect_attempt(without_projects(pick), StatusCode::OK);
        prop_assert_eq!(attempt, expected);
        prop_assert_eq!(by_owner, StatusCode::OK);
    }

    #[test]
    fn test_store_task_property_an_outsider_moves_no_task_in_or_out(
        is_job in any::<bool>(),
        is_foreign in any::<bool>(),
        start in prop::sample::select(vec![TaskStart::Now, TaskStart::Later]),
    ) {
        let test = TestServer::start();
        let (statuses, before) = block_on(async {
            let neighbours = start_neighbours(&test, OTHER_NAME).await;
            let own_id = neighbours.outsider.workspace_id;
            let other_id = neighbours.other_workspace_id;
            let (kept_in, moved_to) = if is_foreign {
                (other_id, own_id)
            } else {
                (own_id, other_id)
            };
            let task = Task {
                schedule: is_job.then(nightly_schedule),
                ..workspace_task(kept_in)
            };
            let owner = &neighbours.owner;
            save_task(&test, owner, task.clone(), TaskStart::Later).await;
            let before = read_state(&test);

            let task = Task {
                place: TaskPlace::InWorkspace { workspace_id: moved_to },
                ..task
            };
            let path = task_path(task.id);
            let update = UpdateTaskRequest { task: task.clone() };
            let save = SaveTaskRequest { task, start };
            let outsider = &neighbours.outsider.owner;
            let updated = test.put(outsider, &path, &update).await.status;
            let saved = test.post(outsider, TASKS, &save).await.status;
            ([updated, saved], before)
        });

        prop_assert_eq!(statuses, [StatusCode::FORBIDDEN; 2]);
        prop_assert_eq!(read_state(&test), before);
    }
}
