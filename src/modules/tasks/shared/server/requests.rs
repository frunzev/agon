use axum::Router;
use axum::routing::{get, post};

use super::run_tokens::check_repository_access;
use super::runs::{
    cancel_run, list_runs, list_task_runs, retry_run, send_chat_message,
    show_run, start_task_run,
};
use crate::devices::SharedServer;
use crate::tasks::shared::{
    RUN, RUN_CANCEL, RUN_MESSAGES, RUN_REPOSITORY_ACCESS, RUN_RETRY, RUNS,
    TASK_RUNS,
};

pub fn answer_run_requests() -> Router<SharedServer> {
    Router::new()
        .route(TASK_RUNS, get(list_task_runs).post(start_task_run))
        .route(RUNS, get(list_runs))
        .route(RUN, get(show_run))
        .route(RUN_CANCEL, post(cancel_run))
        .route(RUN_RETRY, post(retry_run))
        .route(RUN_MESSAGES, post(send_chat_message))
        .route(RUN_REPOSITORY_ACCESS, post(check_repository_access))
}
