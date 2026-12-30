use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use agon_shared::clock::SystemClock;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use serde_json::Value;

use crate::support::response_rewriting::rewrite_json_response;
use crate::support::tampering_server::TamperingServer;

pub type AnswerChange = fn(&mut Value);
type SharedChange = Arc<Mutex<Option<ChangedRoute>>>;
pub type AnswerChangingServer = TamperingServer<SharedChange>;

#[derive(Clone, Copy, Debug)]
pub struct ChangedRoute {
    pub route_start: &'static str,
    pub change: AnswerChange,
}

impl AnswerChangingServer {
    pub fn start() -> Result<Self, String> {
        let shared_change = SharedChange::default();
        let changing =
            from_fn_with_state(Arc::clone(&shared_change), change_answer);
        let clock = Arc::new(SystemClock);
        Self::serve(shared_change, clock, |router| router.layer(changing))
    }

    pub fn change_answers(&self, changed_route: ChangedRoute) {
        *lock_change(&self.tampering) = Some(changed_route);
    }

    pub fn answer_honestly(&self) {
        *lock_change(&self.tampering) = None;
    }
}

async fn change_answer(
    State(shared_change): State<SharedChange>,
    request: Request,
    next: Next,
) -> Response {
    let is_reading = request.method() == Method::GET;
    let path = request.uri().path().to_owned();
    let response = next.run(request).await;
    let changed_route = *lock_change(&shared_change);
    match changed_route {
        Some(changed_route)
            if is_reading && path.starts_with(changed_route.route_start) =>
        {
            rewrite_json_response(response, changed_route.change).await
        }
        _ => response,
    }
}

fn lock_change(
    shared_change: &SharedChange,
) -> MutexGuard<'_, Option<ChangedRoute>> {
    shared_change.lock().unwrap_or_else(PoisonError::into_inner)
}
