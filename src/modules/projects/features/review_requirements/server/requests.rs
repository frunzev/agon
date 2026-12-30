use axum::Router;
use axum::routing::get;

use super::requirement_reviews::{
    list_requirement_reviews, set_requirement_review,
};
use crate::devices::SharedServer;
use crate::projects::shared::PROJECT_REQUIREMENT_REVIEWS;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new().route(
        PROJECT_REQUIREMENT_REVIEWS,
        get(list_requirement_reviews).put(set_requirement_review),
    )
}
