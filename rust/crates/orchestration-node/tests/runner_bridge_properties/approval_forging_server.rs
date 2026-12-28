use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use orchestration_api::routes::APPROVALS;
use orchestration_core::identifiers::generate_uuid;
use orchestration_server::SystemClock;
use serde_json::{Value, json};

use crate::support::response_rewriting::{
    rewrite_json_response, shift_first_byte,
};
use crate::support::tampering_server::TamperingServer;

const APPROVED: &str = "approved";
const DENIED: &str = "denied";
const FORGED_BRANCH: &str = "forged/branch";

pub type ApprovalForgingServer = TamperingServer<Arc<ForgeryState>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApprovalForgery {
    FlippedDecision,
    ForeignDecider,
    ChangedSignature,
    ChangedAction,
    RemovedApproval,
    LostAnswer,
}

#[derive(Debug, Default)]
pub struct ForgeryState {
    forgery: Mutex<Option<ApprovalForgery>>,
    listing_count: AtomicUsize,
    request_count: AtomicUsize,
}

impl ApprovalForgingServer {
    pub fn start() -> Result<Self, String> {
        let state = Arc::new(ForgeryState::default());
        let forging =
            from_fn_with_state(Arc::clone(&state), forge_approval_answer);
        let clock = Arc::new(SystemClock);
        Self::serve(state, clock, |router| router.layer(forging))
    }

    pub fn forge(&self, forgery: ApprovalForgery) {
        *lock_forgery(&self.tampering) = Some(forgery);
    }

    pub fn answer_honestly(&self) {
        *lock_forgery(&self.tampering) = None;
    }

    pub fn count_listings(&self) -> usize {
        self.tampering.listing_count.load(Ordering::SeqCst)
    }

    pub fn count_requests(&self) -> usize {
        self.tampering.request_count.load(Ordering::SeqCst)
    }
}

async fn forge_approval_answer(
    State(state): State<Arc<ForgeryState>>,
    request: Request,
    next: Next,
) -> Response {
    let is_about_approvals = request.uri().path() == APPROVALS;
    let is_listing = is_about_approvals && request.method() == Method::GET;
    let is_request = is_about_approvals && request.method() == Method::POST;
    if is_listing {
        state.listing_count.fetch_add(1, Ordering::SeqCst);
    }
    let response = next.run(request).await;
    if is_request {
        state.request_count.fetch_add(1, Ordering::SeqCst);
    }

    let chosen_forgery = *lock_forgery(&state);
    match chosen_forgery {
        Some(ApprovalForgery::LostAnswer) if is_request => {
            StatusCode::BAD_GATEWAY.into_response()
        }
        Some(forgery) if is_listing => {
            let forge_approvals =
                |approvals: &mut Value| forge_listing(approvals, forgery);
            rewrite_json_response(response, forge_approvals).await
        }
        _ => response,
    }
}

fn forge_listing(approvals: &mut Value, forgery: ApprovalForgery) {
    if let Some(listed) = approvals.as_array_mut() {
        if forgery == ApprovalForgery::RemovedApproval {
            listed.clear();
        }
        for approval in listed.iter_mut() {
            forge_approval(approval, forgery);
        }
    }
}

fn forge_approval(approval: &mut Value, forgery: ApprovalForgery) {
    if approval["decision"].is_null() {
        return;
    }
    let decision = &mut approval["decision"];
    match forgery {
        ApprovalForgery::RemovedApproval | ApprovalForgery::LostAnswer => {}
        ApprovalForgery::FlippedDecision => {
            let flipped = if decision["decision"] == json!(APPROVED) {
                DENIED
            } else {
                APPROVED
            };
            decision["decision"] = json!(flipped);
        }
        ApprovalForgery::ForeignDecider => {
            decision["decided_by"] = json!(generate_uuid());
        }
        ApprovalForgery::ChangedSignature => {
            shift_first_byte(&mut decision["signature"]);
        }
        ApprovalForgery::ChangedAction => {
            approval["action"]["branch"] = json!(FORGED_BRANCH);
        }
    }
}

fn lock_forgery(
    state: &ForgeryState,
) -> MutexGuard<'_, Option<ApprovalForgery>> {
    state.forgery.lock().unwrap_or_else(PoisonError::into_inner)
}
