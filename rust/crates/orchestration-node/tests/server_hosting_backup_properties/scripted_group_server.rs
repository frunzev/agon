use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use orchestration_api::routes::SERVER_GROUP;
use orchestration_server::SystemClock;
use serde_json::{Map, Value};

use crate::support::response_rewriting::rewrite_json_response;
use crate::support::tampering_server::TamperingServer;

pub type GroupFields = Map<String, Value>;
type SharedScript = Arc<Mutex<VecDeque<GroupFields>>>;
pub type ScriptedGroupServer = TamperingServer<SharedScript>;

impl ScriptedGroupServer {
    pub fn start_scripted() -> Result<Self, String> {
        let script = SharedScript::default();
        let changing =
            from_fn_with_state(Arc::clone(&script), change_next_group);
        let clock = Arc::new(SystemClock);
        Self::serve(script, clock, |router| router.layer(changing))
    }

    pub fn change_next_groups(&self, changes: Vec<GroupFields>) {
        *lock_script(&self.tampering) = VecDeque::from(changes);
    }

    pub fn count_unread_changes(&self) -> usize {
        lock_script(&self.tampering).len()
    }
}

async fn change_next_group(
    State(script): State<SharedScript>,
    request: Request,
    next: Next,
) -> Response {
    let is_group_reading = request.method() == Method::GET
        && request.uri().path() == SERVER_GROUP;
    let response = next.run(request).await;
    if !is_group_reading {
        return response;
    }
    let changed_fields = lock_script(&script).pop_front();
    rewrite_json_response(response, |group| {
        for (name, value) in changed_fields.unwrap_or_default() {
            group[name] = value;
        }
    })
    .await
}

fn lock_script(
    script: &SharedScript,
) -> MutexGuard<'_, VecDeque<GroupFields>> {
    script.lock().unwrap_or_else(PoisonError::into_inner)
}
