use agon_modules::agents::{
    Rule, SaveRuleRequest, SaveSkillRequest, Skill, SkillUsage,
};
use agon_modules::projects::Project;
use agon_modules::tasks::{RunnerTarget, SaveTaskRequest, TaskStart};
use agon_modules::workflows::SaveWorkflowRequest;
use agon_modules::workspaces::{CreateWorkspaceRequest, WorkspaceProofs};
use agon_shared::ids::WorkspaceId;
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::fixtures::{
    Account, create_account, create_project, one_agent_task, sample_project,
    sealed_key_for,
};
use crate::support::server_properties::library_fixtures::{
    sample_rule, sample_skill,
};
use crate::support::server_properties::test_client::TestServer;
use crate::support::server_properties::workflow_fixtures::{
    release_workflow, workflow_agent,
};

pub const SETUP_CHANGE_COUNT: usize = 2;

#[derive(Clone, Copy, Debug)]
pub enum Operation {
    SaveProject,
    SaveSkill,
    SaveRule,
    StartPairing,
    CreateWorkspace,
    SaveTaskForLater,
    SaveTaskAndStart,
    CreateWorkflow,
    ListProjects,
}

impl Operation {
    pub fn changes_state(self) -> bool {
        !matches!(self, Self::ListProjects)
    }
}

pub fn operation_strategy() -> impl Strategy<Value = Operation> {
    prop_oneof![
        Just(Operation::SaveProject),
        Just(Operation::SaveSkill),
        Just(Operation::SaveRule),
        Just(Operation::StartPairing),
        Just(Operation::CreateWorkspace),
        Just(Operation::SaveTaskForLater),
        Just(Operation::SaveTaskAndStart),
        Just(Operation::CreateWorkflow),
        Just(Operation::ListProjects),
    ]
}

pub fn count_changes(operations: &[Operation]) -> usize {
    operations
        .iter()
        .filter(|operation| operation.changes_state())
        .count()
}

pub async fn perform_operation(
    test: &TestServer,
    account: &Account,
    project: &Project,
    operation: Operation,
) -> StatusCode {
    let owner = &account.owner;
    let response = match operation {
        Operation::SaveProject => {
            let project = sample_project(account.workspace_id);
            let request =
                agon_modules::projects::SaveProjectRequest { project };
            test.post(owner, "/projects", &request).await
        }
        Operation::SaveSkill => {
            let request = SaveSkillRequest {
                skill: Skill {
                    usage: SkillUsage::WhenChosen,
                    ..sample_skill("ios-release")
                },
            };
            test.post(owner, "/skills", &request).await
        }
        Operation::SaveRule => {
            let request = SaveRuleRequest {
                rule: Rule {
                    added_at: test.now(),
                    ..sample_rule("Never push to main", true)
                },
            };
            test.post(owner, "/rules", &request).await
        }
        Operation::StartPairing => {
            test.post_empty(owner, "/pairing/sessions").await
        }
        Operation::CreateWorkspace => {
            let workspace_id = WorkspaceId(Uuid::new_v4());
            let request = CreateWorkspaceRequest {
                name: "personal".to_owned(),
                sealed_workspace_key: sealed_key_for(workspace_id),
                shared_skills: Vec::<Skill>::new(),
                proofs: WorkspaceProofs::default(),
            };
            test.post(owner, "/workspaces", &request).await
        }
        Operation::SaveTaskForLater => {
            save_task_request(test, account, project, TaskStart::Later).await
        }
        Operation::SaveTaskAndStart => {
            save_task_request(test, account, project, TaskStart::Now).await
        }
        Operation::CreateWorkflow => {
            let workflow = release_workflow(
                workflow_agent("plan", RunnerTarget::AnyFreeRunner),
                workflow_agent("build", RunnerTarget::AnyFreeRunner),
            );
            let request = SaveWorkflowRequest { workflow };
            test.post(owner, "/workflows", &request).await
        }
        Operation::ListProjects => test.get(owner, "/projects").await,
    };
    response.status
}

pub async fn perform_in_new_project(
    test: &TestServer,
    operations: &[Operation],
) -> Account {
    let account = create_account(test).await;
    let project = create_project(test, &account).await;
    for operation in operations {
        perform_operation(test, &account, &project, *operation).await;
    }
    account
}

async fn save_task_request(
    test: &TestServer,
    account: &Account,
    project: &Project,
    start: TaskStart,
) -> crate::support::server_properties::test_client::TestResponse {
    let task = one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None);
    let request = SaveTaskRequest { task, start };
    test.post(&account.owner, "/tasks", &request).await
}
