use agon_modules::projects::{PROJECTS, Project};
use agon_modules::tasks::{
    RUNS, Run, RunnerTarget, SendChatMessageRequest, TASKS, Task,
};
use agon_modules::workspaces::{WORKSPACES, Workspace};
use agon_shared::ids::{TaskId, WorkspaceId};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, save_project_in, save_waiting_task, start_task,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, one_agent_task,
};
use crate::support::server_properties::follow_up_fixtures::person_message;
use crate::support::server_properties::helper_device::pair_helper;
use crate::support::server_properties::run_fixtures::run_path;
use crate::support::server_properties::run_requests::{
    cancel_run, list_task_runs, retry_run,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const OUTSIDER_CASES: u32 = 6;
const MOST_ITEMS: usize = 3;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";

pub struct Neighbours {
    pub owner: Account,
    pub outsider: Account,
    pub other_workspace_id: WorkspaceId,
}

pub async fn start_neighbours(test: &TestServer, name: &str) -> Neighbours {
    let owner = create_account(test).await;
    let outsider = pair_helper(test, &owner).await;
    let other_workspace_id = create_workspace(test, &owner, name).await;
    Neighbours {
        owner,
        outsider,
        other_workspace_id,
    }
}

async fn start_other_run(test: &TestServer, neighbours: &Neighbours) -> Run {
    let owner = &neighbours.owner;
    let workspace_id = neighbours.other_workspace_id;
    let project = save_project_in(test, owner, workspace_id).await;
    let task = one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None);
    start_task(test, owner, task).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OUTSIDER_CASES))]

    #[test]
    fn test_list_workspaces_property_an_outsider_sees_only_its_own(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (neighbours, seen, all) = block_on(async {
            let neighbours = start_neighbours(&test, &name).await;
            let outsider = &neighbours.outsider.owner;
            let owner = &neighbours.owner.owner;
            let seen: Vec<Workspace> =
                test.get(outsider, WORKSPACES).await.json();
            let all: Vec<Workspace> = test.get(owner, WORKSPACES).await.json();
            (neighbours, seen, all)
        });

        prop_assert_eq!(seen.len(), 1);
        prop_assert_eq!(seen[0].id, neighbours.outsider.workspace_id);
        prop_assert_eq!(all.len(), 2);
    }

    #[test]
    fn test_list_tasks_property_an_outsider_sees_only_its_workspaces(
        own_count in 0..=MOST_ITEMS,
        other_count in 1..=MOST_ITEMS,
    ) {
        let test = TestServer::start();
        let (mut own_ids, mut seen_ids, projects) = block_on(async {
            let neighbours = start_neighbours(&test, "other").await;
            let owner = &neighbours.owner;
            let own_id = owner.workspace_id;
            let own = save_project_in(&test, owner, own_id).await;
            let other_id = neighbours.other_workspace_id;
            let other = save_project_in(&test, owner, other_id).await;
            let mut own_ids: Vec<TaskId> = Vec::new();
            for _task in 0..own_count {
                let task = save_waiting_task(&test, owner, own.id).await;
                own_ids.push(task.id);
            }
            for _task in 0..other_count {
                save_waiting_task(&test, owner, other.id).await;
            }
            let outsider = &neighbours.outsider.owner;
            let tasks: Vec<Task> = test.get(outsider, TASKS).await.json();
            let seen_ids: Vec<TaskId> =
                tasks.iter().map(|task| task.id).collect();
            let projects: Vec<Project> =
                test.get(outsider, PROJECTS).await.json();
            (own_ids, seen_ids, (own, projects))
        });

        own_ids.sort();
        seen_ids.sort();
        prop_assert_eq!(seen_ids, own_ids);
        let (own_project, seen_projects) = projects;
        prop_assert_eq!(seen_projects, vec![own_project]);
    }

    #[test]
    fn test_show_run_property_an_outsider_reads_no_run(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (listed, listed_of_task, shown, owned) = block_on(async {
            let neighbours = start_neighbours(&test, &name).await;
            let run = start_other_run(&test, &neighbours).await;
            let outsider = &neighbours.outsider;
            let listed: Vec<Run> =
                test.get(&outsider.owner, RUNS).await.json();
            let of_task = list_task_runs(&test, outsider, run.task_id).await;
            let shown = test.get(&outsider.owner, &run_path(&run)).await;
            let owner = &neighbours.owner.owner;
            let owned = test.get(owner, &run_path(&run)).await;
            (listed, of_task, shown.status, owned.status)
        });

        prop_assert_eq!(listed, Vec::new());
        prop_assert_eq!(listed_of_task, Vec::new());
        prop_assert_eq!(shown, StatusCode::FORBIDDEN);
        prop_assert_eq!(owned, StatusCode::OK);
    }

    #[test]
    fn test_change_client_run_property_an_outsider_changes_no_run(
        message_number in 0..MOST_ITEMS,
    ) {
        let test = TestServer::start();
        let (statuses, state_before) = block_on(async {
            let neighbours = start_neighbours(&test, "other").await;
            let run = start_other_run(&test, &neighbours).await;
            let state_before = read_state(&test);
            let outsider = &neighbours.outsider;
            let messages_path = format!("{}/messages", run_path(&run));
            let request = SendChatMessageRequest {
                message: person_message(&test, message_number), task_proof: None, };
            let sent =
                test.post(&outsider.owner, &messages_path, &request).await;
            let cancelled = cancel_run(&test, outsider, &run).await;
            let retried = retry_run(&test, outsider, &run).await;
            let statuses = [sent.status, cancelled.status, retried.status];
            (statuses, state_before)
        });

        prop_assert_eq!(statuses, [StatusCode::FORBIDDEN; 3]);
        prop_assert_eq!(read_state(&test), state_before);
    }
}
