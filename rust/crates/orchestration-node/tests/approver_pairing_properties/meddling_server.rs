use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use orchestration_server::SystemClock;
use serde_json::{Value, json};

use crate::support::response_rewriting::{
    rewrite_json_response, shift_first_byte,
};
use crate::support::tampering_server::TamperingServer;

const BODY_LIMIT: usize = 16 * 1024 * 1024;
const SESSIONS_PREFIX: &str = "/pairing/sessions/";
const NONCE_SUFFIX: &str = "/nonce";
const ENDING_SUFFIXES: [&str; 3] = ["/cancel", "/reject", "/approve"];
const PATH_SEPARATOR: char = '/';
pub const REFUSED_ENDING_MESSAGE: &str = "the ending was refused on purpose";
const FOREIGN_NAME: &str = "another-laptop";
const FOREIGN_ROLE: &str = "runner";
const FOREIGN_BYTE: u8 = 7;
const FOREIGN_BYTE_COUNT: usize = 32;

pub type SharedMeddling = Arc<Mutex<Meddling>>;
pub type MeddlingServer = TamperingServer<SharedMeddling>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndingAnswer {
    Forwarded,
    Swallowed,
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoiningRewrite {
    SigningKey,
    SealingKey,
    JoinerNonce,
    ApproverNonce,
    HiddenJoinerNonce,
    Name,
    Role,
}

#[derive(Debug)]
pub struct Meddling {
    ending_answer: EndingAnswer,
    joining_rewrite: Option<JoiningRewrite>,
    revealed_nonces: Vec<Value>,
}

impl JoiningRewrite {
    fn field_name(self) -> &'static str {
        match self {
            Self::SigningKey => "signing_public_key",
            Self::SealingKey => "sealing_public_key",
            Self::JoinerNonce | Self::HiddenJoinerNonce => "joiner_nonce",
            Self::ApproverNonce => "approver_nonce",
            Self::Name => "name",
            Self::Role => "role",
        }
    }

    fn rewrite(self, shown: &Value) -> Value {
        match self {
            Self::HiddenJoinerNonce => Value::Null,
            Self::Name => json!(FOREIGN_NAME),
            Self::Role => json!(FOREIGN_ROLE),
            Self::SigningKey
            | Self::SealingKey
            | Self::JoinerNonce
            | Self::ApproverNonce => rewrite_bytes(shown),
        }
    }

    fn rewrite_view(self, view: &mut Value) {
        let field_pointer = format!("/joining/{}", self.field_name());
        if let Some(shown_field) = view.pointer_mut(&field_pointer) {
            *shown_field = self.rewrite(shown_field);
        }
    }
}

fn rewrite_bytes(shown_bytes: &Value) -> Value {
    if !shown_bytes.is_array() {
        return json!(vec![FOREIGN_BYTE; FOREIGN_BYTE_COUNT]);
    }
    let mut changed_bytes = shown_bytes.clone();
    shift_first_byte(&mut changed_bytes);
    changed_bytes
}

impl MeddlingServer {
    pub fn start() -> Result<Self, String> {
        let meddling = Arc::new(Mutex::new(Meddling {
            ending_answer: EndingAnswer::Forwarded,
            joining_rewrite: None,
            revealed_nonces: Vec::new(),
        }));
        let middleware =
            from_fn_with_state(Arc::clone(&meddling), meddle_with_pairing);
        let clock = Arc::new(SystemClock);
        Self::serve(meddling, clock, |router| router.layer(middleware))
    }

    pub fn answer_endings(&self, ending_answer: EndingAnswer) {
        lock_meddling(&self.tampering).ending_answer = ending_answer;
    }

    pub fn rewrite_joining(&self, joining_rewrite: Option<JoiningRewrite>) {
        lock_meddling(&self.tampering).joining_rewrite = joining_rewrite;
    }

    pub fn list_revealed_nonces(&self) -> Vec<Value> {
        lock_meddling(&self.tampering).revealed_nonces.clone()
    }
}

async fn meddle_with_pairing(
    State(meddling): State<SharedMeddling>,
    request: Request,
    next: Next,
) -> Response {
    let path = request.uri().path().to_owned();
    let Some(session_route) = path.strip_prefix(SESSIONS_PREFIX) else {
        return next.run(request).await;
    };
    let method = request.method().clone();
    let is_ending = ENDING_SUFFIXES
        .iter()
        .any(|suffix| session_route.ends_with(suffix));
    if method == Method::POST && is_ending {
        let ending_answer = lock_meddling(&meddling).ending_answer;
        return answer_ending(ending_answer, request, next).await;
    }
    if method == Method::POST && session_route.ends_with(NONCE_SUFFIX) {
        return record_revealed_nonce(&meddling, request, next).await;
    }
    let is_session_view = !session_route.contains(PATH_SEPARATOR);
    let joining_rewrite = lock_meddling(&meddling).joining_rewrite;
    let response = next.run(request).await;
    match joining_rewrite {
        Some(rewrite) if method == Method::GET && is_session_view => {
            let rewrite_view = |view: &mut Value| rewrite.rewrite_view(view);
            rewrite_json_response(response, rewrite_view).await
        }
        _ => response,
    }
}

async fn answer_ending(
    ending_answer: EndingAnswer,
    request: Request,
    next: Next,
) -> Response {
    match ending_answer {
        EndingAnswer::Forwarded => next.run(request).await,
        EndingAnswer::Swallowed => StatusCode::NO_CONTENT.into_response(),
        EndingAnswer::Refused => {
            (StatusCode::CONFLICT, REFUSED_ENDING_MESSAGE).into_response()
        }
    }
}

async fn record_revealed_nonce(
    meddling: &SharedMeddling,
    request: Request,
    next: Next,
) -> Response {
    let (parts, body) = request.into_parts();
    let Ok(body_bytes) = to_bytes(body, BODY_LIMIT).await else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    let revealed: Value =
        serde_json::from_slice(&body_bytes).unwrap_or_default();
    lock_meddling(meddling)
        .revealed_nonces
        .push(revealed["nonce"].clone());
    let forwarded = Request::from_parts(parts, Body::from(body_bytes));
    next.run(forwarded).await
}

fn lock_meddling(meddling: &SharedMeddling) -> MutexGuard<'_, Meddling> {
    meddling.lock().unwrap_or_else(PoisonError::into_inner)
}
