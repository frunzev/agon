use agon_modules::tasks::{Schedule, Task, TaskStart, start_due_jobs};
use agon_modules::workflows::Workflow;
use agon_shared::scope::WorkspaceScope;
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, nightly_schedule, read_last_audit_event, task_path,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, create_project, save_task,
};
use crate::support::server_properties::run_requests::list_task_runs;
use crate::support::server_properties::signature_check_fixtures::sign_as;
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::workflow_fixtures::{
    change_workflow, create_signed_workflow, workflow_task,
    workflow_with_connections,
};

const MOVE_CASES: u32 = 8;
const OTHER_WORKSPACE: &str = "elsewhere";
const REFUSAL: &str = "this workflow is not available in this workspace";

#[derive(Clone, Copy, Debug)]
struct WorkflowMove {
    stays_here: bool,
    is_signed: bool,
}

impl WorkflowMove {
    const fn takes_it_away(self) -> bool {
        self.is_signed && !self.stays_here
    }
}

fn any_move() -> impl Strategy<Value = WorkflowMove> {
    (any::<bool>(), any::<bool>()).prop_map(|(stays_here, is_signed)| {
        WorkflowMove {
            stays_here,
            is_signed,
        }
    })
}

async fn move_workflow(
    test: &TestServer,
    account: &Account,
    workflow: Workflow,
    workflow_move: WorkflowMove,
) {
    let other_id = create_workspace(test, account, OTHER_WORKSPACE).await;
    let mut workspaces = vec![other_id];
    if workflow_move.stays_here {
        workspaces.push(account.workspace_id);
    }
    let moved = Workflow {
        availability: WorkspaceScope::OnlyWorkspaces { workspaces },
        ..workflow
    };
    let changed = change_workflow(test, account, moved).await;
    if workflow_move.is_signed {
        sign_as(test, &account.owner, &changed).await;
    }
}

async fn save_work_of_a_moved_workflow(
    test: &TestServer,
    account: &Account,
    schedule: Option<Schedule>,
    workflow_move: WorkflowMove,
) -> Task {
    let project = create_project(test, account).await;
    let workflow = workflow_with_connections(1, &[]);
    let signed = create_signed_workflow(test, account, workflow).await;
    let task = Task {
        schedule,
        ..workflow_task(project.id, signed.id)
    };
    let saved = save_task(test, account, task, TaskStart::Later).await;
    move_workflow(test, account, signed, workflow_move).await;
    saved.task
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MOVE_CASES))]

    #[test]
    fn test_start_run_property_a_workflow_starts_only_in_its_workspaces(
        workflow_move in any_move(),
    ) {
        let test = TestServer::start();
        let (response, runs) = block_on(async {
            let account = create_account(&test).await;
            let task = save_work_of_a_moved_workflow(
                &test,
                &account,
                None,
                workflow_move,
            )
            .await;
            let path = format!("{}/runs", task_path(task.id));
            let response = test.post_empty(&account.owner, &path).await;
            let runs = list_task_runs(&test, &account, task.id).await;
            (response, runs)
        });

        if workflow_move.takes_it_away() {
            let refused = StatusCode::UNPROCESSABLE_ENTITY;
            prop_assert_eq!(response.status, refused);
            prop_assert_eq!(response.error_message(), REFUSAL);
            prop_assert_eq!(runs, Vec::new());
        } else {
            prop_assert_eq!(response.status, StatusCode::CREATED);
            prop_assert_eq!(runs.len(), 1);
        }
    }

    #[test]
    fn test_start_due_jobs_property_a_job_tells_why_it_did_not_start(
        workflow_move in any_move(),
    ) {
        let test = TestServer::start();
        let (title, run_count, event) = block_on(async {
            let account = create_account(&test).await;
            let job = save_work_of_a_moved_workflow(
                &test,
                &account,
                Some(nightly_schedule()),
                workflow_move,
            )
            .await;
            test.clock.advance(TimeDelta::days(1));
            start_due_jobs(&test.server).expect("the scheduler saves");
            let runs = list_task_runs(&test, &account, job.id).await;
            let event = read_last_audit_event(&test, &account).await;
            (job.title, runs.len(), event)
        });

        let (expected_count, expected_event) = if workflow_move.takes_it_away()
        {
            (0, format!("Could not start job {title}: {REFUSAL}"))
        } else {
            (1, format!("Started job {title} #1"))
        };
        prop_assert_eq!(run_count, expected_count);
        prop_assert_eq!(event, expected_event);
    }
}
