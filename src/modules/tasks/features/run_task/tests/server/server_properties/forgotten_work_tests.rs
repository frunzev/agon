use agon_modules::projects::{
    AgentAccess, PROJECTS, Project, Repository, SaveProjectRequest,
};
use agon_modules::tasks::{
    ForgottenWork, HeartbeatRequest, RUNNER_HEARTBEAT, Runner,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{ProjectId, TaskId, WorkspaceId};
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::claim_fixtures::pair_runners;
use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, project_path, save_project_in, save_waiting_task,
    task_path,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, heartbeat_with,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::start_group;
use crate::support::server_properties::test_client::{TestServer, block_on};

const FORGOTTEN_WORK_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 2;
const DOOMED_ADDRESS: &str = "github.com/acme/doomed";
const KEPT_ADDRESS: &str = "github.com/acme/kept";
const SHARED_ADDRESS: &str = "github.com/acme/shared";
const NEVER_USED_ADDRESS: &str = "github.com/acme/never-used";

fn project_with(workspace_id: WorkspaceId, addresses: &[&str]) -> Project {
    let mut repositories = Vec::new();
    for address in addresses {
        repositories.push(Repository {
            address: (*address).to_owned(),
            default_branch: "main".to_owned(),
            agent_access: AgentAccess::ReadOnly,
        });
    }
    Project {
        id: ProjectId(Uuid::new_v4()),
        workspace_id,
        name: format!("project-{}", Uuid::new_v4().simple()),
        repositories,
        approval_policy: None,
        proof: None,
    }
}

async fn save_project_with(
    test: &TestServer,
    account: &Account,
    addresses: &[&str],
) -> Project {
    let request = SaveProjectRequest {
        project: project_with(account.workspace_id, addresses),
    };
    let response = test.post(&account.owner, PROJECTS, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

async fn answer_heartbeat(
    test: &TestServer,
    runner: &DeviceIdentity,
    heartbeat: &HeartbeatRequest,
) -> ForgottenWork {
    let response = test.post(runner, RUNNER_HEARTBEAT, heartbeat).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

async fn first_runner(test: &TestServer, account: &Account) -> DeviceIdentity {
    let mut runners = pair_runners(test, account, 1, RUNNER_SLOTS).await;
    runners.remove(0)
}

fn holding(
    held_tasks: Vec<TaskId>,
    cached_repositories: &[&str],
) -> HeartbeatRequest {
    HeartbeatRequest {
        held_tasks,
        cached_repositories: cached_repositories
            .iter()
            .map(|address| (*address).to_owned())
            .collect(),
        ..heartbeat_with(&[], RUNNER_SLOTS, 0)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FORGOTTEN_WORK_CASES))]

    #[test]
    fn test_receive_heartbeat_property_names_only_tasks_deleted_here(
        deletions in prop::collection::vec(any::<bool>(), 0..4),
        unknown_count in 0_usize..4,
    ) {
        let test = TestServer::start();
        let (answer, deleted_tasks) = block_on(async {
            let account = create_account(&test).await;
            let runner = first_runner(&test, &account).await;
            let project =
                save_project_in(&test, &account, account.workspace_id).await;
            let mut held_tasks = Vec::new();
            for _ in 0..unknown_count {
                held_tasks.push(TaskId(Uuid::new_v4()));
            }
            let mut deleted_tasks = Vec::new();
            for is_deleted in deletions {
                let task = save_waiting_task(&test, &account, project.id).await;
                held_tasks.push(task.id);
                if is_deleted {
                    let path = task_path(task.id);
                    assert_deleted(&test.delete(&account.owner, &path).await);
                    deleted_tasks.push(task.id);
                }
            }
            let heartbeat = holding(held_tasks, &[]);
            let answer = answer_heartbeat(&test, &runner, &heartbeat).await;
            (answer, deleted_tasks)
        });

        prop_assert_eq!(answer.forgotten_tasks, deleted_tasks);
    }

    #[test]
    fn test_receive_heartbeat_property_names_the_term_of_the_server(
        unknown_count in 0_usize..4,
    ) {
        let fixture = block_on(start_group());
        let answer = block_on(async {
            let runner = first_runner(&fixture.active, &fixture.account).await;
            let mut held_tasks = Vec::new();
            for _ in 0..unknown_count {
                held_tasks.push(TaskId(Uuid::new_v4()));
            }
            let heartbeat = holding(held_tasks, &[NEVER_USED_ADDRESS]);
            answer_heartbeat(&fixture.active, &runner, &heartbeat).await
        });

        let group = read_state(&fixture.active).server_group;
        prop_assert!(group.term.is_some());
        let expected = ForgottenWork {
            term_number: group.term_number(),
            ..ForgottenWork::default()
        };
        prop_assert_eq!(answer, expected);
    }

    #[test]
    fn test_receive_heartbeat_property_names_only_copies_of_deleted_projects(
        is_project_deleted in any::<bool>(),
        is_address_shared in any::<bool>(),
    ) {
        let test = TestServer::start();
        let answer = block_on(async {
            let account = create_account(&test).await;
            let runner = first_runner(&test, &account).await;
            let mut doomed_addresses = vec![DOOMED_ADDRESS];
            let mut kept_addresses = vec![KEPT_ADDRESS];
            if is_address_shared {
                doomed_addresses.push(SHARED_ADDRESS);
                kept_addresses.push(SHARED_ADDRESS);
            }
            let doomed =
                save_project_with(&test, &account, &doomed_addresses).await;
            save_project_with(&test, &account, &kept_addresses).await;
            if is_project_deleted {
                let path = project_path(doomed.id);
                assert_deleted(&test.delete(&account.owner, &path).await);
            }
            let cached = [
                DOOMED_ADDRESS,
                KEPT_ADDRESS,
                SHARED_ADDRESS,
                NEVER_USED_ADDRESS,
            ];
            let heartbeat = holding(Vec::new(), &cached);
            answer_heartbeat(&test, &runner, &heartbeat).await
        });

        let mut expected_unused = Vec::new();
        if is_project_deleted {
            expected_unused.push(DOOMED_ADDRESS.to_owned());
        }
        prop_assert_eq!(answer.unused_repositories, expected_unused);
        prop_assert!(answer.forgotten_tasks.is_empty());
    }
}

#[test]
fn the_heartbeat_answer_still_describes_the_runner() {
    let test = TestServer::start();
    let runner_view = block_on(async {
        let account = create_account(&test).await;
        let runner = first_runner(&test, &account).await;
        let heartbeat = holding(vec![TaskId(Uuid::new_v4())], &[]);
        let response = test.post(&runner, RUNNER_HEARTBEAT, &heartbeat).await;
        response.json::<Runner>()
    });

    assert_eq!(runner_view.slots_total, RUNNER_SLOTS);
}
