use axum::http::StatusCode;
use orchestration_api::catalog::{AddRepositoryRequest, SaveProjectRequest};
use orchestration_api::routes::PROJECTS;
use orchestration_api::work::RunAssignment;
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::{DeviceId, ProjectId};
use orchestration_core::local_folders::{LocalFolder, render_local_address};
use orchestration_core::workspace::{AgentAccess, Project, Repository};
use orchestration_security::identity::DeviceIdentity;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::claim_fixtures::{claim, pair_runners, queue_runs};
use crate::fixtures::{Account, create_account, sample_project};
use crate::test_client::{TestServer, block_on};

const MAXIMUM_RUNNERS: u8 = 4;
const MAXIMUM_CLAIMS: usize = 16;

fn any_folder_path() -> impl Strategy<Value = String> {
    "(/[A-Za-z0-9_-]{1,8}){1,4}"
}

pub fn folder_repository(device_id: &DeviceId, path: &str) -> Repository {
    let folder = LocalFolder {
        device_id: device_id.clone(),
        path: path.to_owned(),
    };
    Repository {
        address: render_local_address(&folder)
            .expect("generated folders are valid"),
        default_branch: "main".to_owned(),
        agent_access: AgentAccess::PushAfterApproval,
    }
}

pub fn folders_on_two_devices() -> impl Strategy<Value = [Repository; 2]> {
    let two_paths = (any_folder_path(), any_folder_path());
    two_paths.prop_map(|(first_path, second_path)| {
        let first = DeviceId("aa11".to_owned());
        let second = DeviceId("bb22".to_owned());
        [
            folder_repository(&first, &first_path),
            folder_repository(&second, &second_path),
        ]
    })
}

fn project_with(project: Project, extra: Repository) -> Project {
    let mut repositories = project.repositories.clone();
    repositories.push(extra);
    Project {
        repositories,
        ..project
    }
}

async fn save_project(
    test: &TestServer,
    account: &Account,
    project: Project,
) -> ProjectId {
    let project_id = project.id;
    let request = SaveProjectRequest { project };
    test.post(&account.owner, PROJECTS, &request).await;
    project_id
}

async fn queue_folder_runs(
    test: &TestServer,
    account: &Account,
    folder: Repository,
    run_count: usize,
) {
    let project = project_with(sample_project(account.workspace_id), folder);
    let project_id = save_project(test, account, project).await;
    let target = RunnerTarget::AnyFreeRunner;
    queue_runs(test, account, project_id, &target, run_count).await;
}

async fn claim_in_order(
    test: &TestServer,
    runners: &[DeviceIdentity],
    claim_order: &[usize],
) -> Vec<RunAssignment> {
    let mut assignments = Vec::new();
    for runner_position in claim_order {
        let runner = &runners[runner_position % runners.len()];
        assignments.extend(claim(test, runner).await.assignment);
    }
    assignments
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_save_project_property_folders_on_two_devices_are_refused(
        [first, second] in folders_on_two_devices(),
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let account = create_account(&test).await;
            let project = project_with(
                project_with(sample_project(account.workspace_id), first),
                second,
            );
            let request = SaveProjectRequest { project };
            test.post(&account.owner, PROJECTS, &request).await.status
        });

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn test_add_repository_property_folder_of_another_device_is_refused(
        path in any_folder_path(),
        [_, second] in folders_on_two_devices(),
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let account = create_account(&test).await;
            let first = folder_repository(&account.owner.device_id(), &path);
            let project =
                project_with(sample_project(account.workspace_id), first);
            let project_id = save_project(&test, &account, project).await;
            let path = format!("/projects/{}/repositories", project_id.0);
            let request = AddRepositoryRequest { repository: second };
            test.post(&account.owner, &path, &request).await.status
        });

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn test_claim_next_run_property_waits_while_the_folder_has_no_runner(
        runner_count in 1_u8..MAXIMUM_RUNNERS,
        claim_order in vec(0_usize..4, 1..MAXIMUM_CLAIMS),
        path in any_folder_path(),
    ) {
        let test = TestServer::start();
        let assignments = block_on(async {
            let account = create_account(&test).await;
            let runners = pair_runners(&test, &account, runner_count, 8).await;
            let owner_id = account.owner.device_id();
            let folder = folder_repository(&owner_id, &path);
            queue_folder_runs(&test, &account, folder, 1).await;
            claim_in_order(&test, &runners, &claim_order).await
        });

        prop_assert!(assignments.is_empty());
    }
}
