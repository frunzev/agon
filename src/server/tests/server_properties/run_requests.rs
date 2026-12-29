use orchestration_api::routes::TASKS;
use orchestration_core::identifiers::TaskId;
use orchestration_core::run::Run;
use orchestration_core::task::Task;

use crate::fixtures::Account;
use crate::test_client::{TestResponse, TestServer};

pub async fn cancel_run(
    test: &TestServer,
    account: &Account,
    run: &Run,
) -> TestResponse {
    let path = format!("/runs/{}/cancel", run.id.0);
    test.post_empty(&account.owner, &path).await
}

pub async fn retry_run(
    test: &TestServer,
    account: &Account,
    run: &Run,
) -> TestResponse {
    let path = format!("/runs/{}/retry", run.id.0);
    test.post_empty(&account.owner, &path).await
}

pub async fn list_task_runs(
    test: &TestServer,
    account: &Account,
    task_id: TaskId,
) -> Vec<Run> {
    let path = format!("/tasks/{}/runs", task_id.0);
    let mut runs: Vec<Run> = test.get(&account.owner, &path).await.json();
    runs.sort_by_key(|run| run.number);
    runs
}

pub async fn read_saved_task(
    test: &TestServer,
    account: &Account,
    task_id: TaskId,
) -> Task {
    let tasks: Vec<Task> = test.get(&account.owner, TASKS).await.json();
    tasks
        .into_iter()
        .find(|task| task.id == task_id)
        .expect("the desk task stays saved")
}
