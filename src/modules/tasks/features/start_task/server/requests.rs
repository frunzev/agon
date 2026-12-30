use axum::Router;
use axum::routing::{get, put};

use super::task_deletion::delete_task;
use super::tasks::{list_tasks, save_task, update_task};
use crate::devices::SharedServer;
use crate::tasks::shared::{TASK, TASKS};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(TASKS, get(list_tasks).post(save_task))
        .route(TASK, put(update_task).delete(delete_task))
}
