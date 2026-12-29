use axum::http::StatusCode;
use orchestration_api::catalog::{AddRepositoryRequest, SaveProjectRequest};
use orchestration_api::routes::{PROJECTS, TASKS};
use orchestration_api::work::{SaveTaskRequest, TaskStart};
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::task::{Schedule, Task};
use orchestration_core::workspace::{Project, Repository};
use proptest::prelude::*;
use uuid::Uuid;

use crate::catalog_tests::address_in_form;
use crate::fixtures::{
    Account, create_account, create_project, one_agent_task, sample_project,
};
use crate::stored_address_properties::old_stored_addresses::repositories_path;
use crate::test_client::{TestResponse, TestServer, block_on};

const REFUSAL_CASES: u32 = 6;
const FIRST_INVALID_MINUTE: u32 = 60;
const ADDRESS_FORM_COUNT: u8 = 3;
const INCOMPLETE_ADDRESS_PATTERN: &str = "[a-z]{0,8}(/[a-z]{1,8})?";

async fn list_projects(test: &TestServer, account: &Account) -> Vec<Project> {
    test.get(&account.owner, PROJECTS).await.json()
}

async fn save_project_then_list(
    test: &TestServer,
    account: &Account,
    project: Project,
) -> (TestResponse, Vec<Project>) {
    let request = SaveProjectRequest { project };
    let response = test.post(&account.owner, PROJECTS, &request).await;
    (response, list_projects(test, account).await)
}

fn repeat_repository(project: Project, address: String) -> Project {
    let repeated = Repository {
        address,
        ..project.repositories[0].clone()
    };
    let mut repositories = project.repositories.clone();
    repositories.push(repeated);
    Project {
        repositories,
        ..project
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_save_project_property_an_unknown_workspace_is_not_found(
        workspace_bits in any::<u128>(),
    ) {
        let test = TestServer::start();
        let (response, projects) = block_on(async {
            let account = create_account(&test).await;
            let unknown_id = WorkspaceId(Uuid::from_u128(workspace_bits));
            let project = sample_project(unknown_id);
            save_project_then_list(&test, &account, project).await
        });

        prop_assert_eq!(response.status, StatusCode::NOT_FOUND);
        prop_assert_eq!(
            response.error_message(),
            "the workspace was not found"
        );
        prop_assert_eq!(projects, Vec::new());
    }

    #[test]
    fn test_save_project_property_one_repository_is_never_listed_twice(
        owner in "[a-z][a-z0-9-]{0,10}",
        name in "[a-z][a-z0-9_-]{0,10}",
        first_form in 0..ADDRESS_FORM_COUNT,
        second_form in 0..ADDRESS_FORM_COUNT,
    ) {
        let test = TestServer::start();
        let (response, projects) = block_on(async {
            let account = create_account(&test).await;
            let mut project = sample_project(account.workspace_id);
            project.repositories[0].address =
                address_in_form(&owner, &name, first_form);
            let repeated_address = address_in_form(&owner, &name, second_form);
            let repeated = repeat_repository(project, repeated_address);
            save_project_then_list(&test, &account, repeated).await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            format!("the project lists github.com/{owner}/{name} twice")
        );
        prop_assert_eq!(projects, Vec::new());
    }

    #[test]
    fn test_add_repository_property_an_incomplete_address_is_refused(
        address in INCOMPLETE_ADDRESS_PATTERN,
    ) {
        let test = TestServer::start();
        let (status, project, projects) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let repository = Repository {
                address,
                ..project.repositories[0].clone()
            };
            let request = AddRepositoryRequest { repository };
            let path = repositories_path(project.id);
            let response = test.post(&account.owner, &path, &request).await;
            let projects = list_projects(&test, &account).await;
            (response.status, project, projects)
        });

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(projects, vec![project]);
    }

    #[test]
    fn test_save_task_property_an_impossible_minute_is_never_scheduled(
        minute in FIRST_INVALID_MINUTE..,
    ) {
        let test = TestServer::start();
        let (response, tasks) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let job = one_agent_task(
                project.id,
                RunnerTarget::AnyFreeRunner,
                Some(Schedule::Hour { minute }),
            );
            let request = SaveTaskRequest {
                task: job,
                start: TaskStart::Later,
            };
            let response = test.post(&account.owner, TASKS, &request).await;
            let tasks: Vec<Task> =
                test.get(&account.owner, TASKS).await.json();
            (response, tasks)
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            format!("minute {minute} is not between 0 and 59")
        );
        prop_assert_eq!(tasks, Vec::new());
    }
}
