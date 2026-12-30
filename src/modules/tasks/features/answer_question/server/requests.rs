use axum::Router;
use axum::routing::{get, post};

use super::person_steps::{answer_person_step, list_person_steps};
use crate::devices::SharedServer;
use crate::tasks::shared::{PERSON_STEPS, RUN_STEP_ANSWER};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(RUN_STEP_ANSWER, post(answer_person_step))
        .route(PERSON_STEPS, get(list_person_steps))
}
