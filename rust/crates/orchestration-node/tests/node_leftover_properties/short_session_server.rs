use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use chrono::{DateTime, TimeDelta, Utc};
use orchestration_api::routes::PAIRING_SESSIONS;
use orchestration_server::SystemClock;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::command_device::CommandDevice;
use crate::support::response_rewriting::rewrite_json_response;
use crate::support::tampering_server::TamperingServer;

pub const SHORT_SESSION_LIFETIME: Duration = Duration::from_millis(500);
pub const SESSION_LIFETIMES: [SessionLifetime; 2] =
    [SessionLifetime::Short, SessionLifetime::Normal];
const STARTED_AT_FIELD: &str = "started_at";
const EXPIRES_AT_FIELD: &str = "expires_at";

pub type ShorteningSwitch = Arc<AtomicBool>;
pub type ShortSessionServer = TamperingServer<ShorteningSwitch>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionLifetime {
    Short,
    Normal,
}

impl ShortSessionServer {
    pub fn start() -> Result<Self, String> {
        let shortening = ShorteningSwitch::default();
        let middleware =
            from_fn_with_state(Arc::clone(&shortening), shorten_sessions);
        let clock = Arc::new(SystemClock);
        Self::serve(shortening, clock, |router| router.layer(middleware))
    }

    pub fn start_pairing_lasting(
        &self,
        approver: &dyn CommandDevice,
        lifetime: SessionLifetime,
    ) -> Result<Value, String> {
        let is_short = lifetime == SessionLifetime::Short;
        self.tampering.store(is_short, Ordering::SeqCst);
        let session = approver.run(&json!({ "command": "start_pairing" }));
        self.tampering.store(false, Ordering::SeqCst);
        session
    }
}

async fn shorten_sessions(
    State(shortening): State<ShorteningSwitch>,
    request: Request,
    next: Next,
) -> Response {
    let is_session_start = request.method() == Method::POST
        && request.uri().path() == PAIRING_SESSIONS;
    let response = next.run(request).await;
    if !is_session_start || !shortening.load(Ordering::SeqCst) {
        return response;
    }
    rewrite_json_response(response, shorten_expiry).await
}

fn shorten_expiry(session: &mut Value) {
    let started_at = session[STARTED_AT_FIELD].as_str().unwrap_or_default();
    let Ok(started_at) = DateTime::parse_from_rfc3339(started_at) else {
        return;
    };
    let lifetime =
        TimeDelta::from_std(SHORT_SESSION_LIFETIME).unwrap_or_default();
    let expires_at = started_at.with_timezone(&Utc) + lifetime;
    session[EXPIRES_AT_FIELD] = json!(expires_at);
}
