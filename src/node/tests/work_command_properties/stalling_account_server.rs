use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use orchestration_api::routes::ACCOUNTS;
use orchestration_server::SystemClock;
use serde_json::Value;

use crate::support::tampering_server::TamperingServer;
use crate::support::test_device::TestDevice;

const BODY_LIMIT: usize = 16 * 1024 * 1024;

pub type SharedStalls = Arc<Mutex<VecDeque<Duration>>>;
pub type StallingAccountServer = TamperingServer<SharedStalls>;

impl StallingAccountServer {
    pub fn start() -> Result<Self, String> {
        let stalls = SharedStalls::default();
        let middleware =
            from_fn_with_state(Arc::clone(&stalls), stall_account_reads);
        let clock = Arc::new(SystemClock);
        Self::serve(stalls, clock, |router| router.layer(middleware))
    }

    pub fn stall_next_account_read(&self, stall: Duration) {
        lock_stalls(&self.tampering).push_back(stall);
    }

    pub fn create_account(
        &self,
        device: &TestDevice,
    ) -> Result<Value, String> {
        device.run(&self.build_create_account_command()?)
    }
}

fn lock_stalls(stalls: &SharedStalls) -> MutexGuard<'_, VecDeque<Duration>> {
    stalls.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn stall_account_reads(
    State(stalls): State<SharedStalls>,
    request: Request,
    next: Next,
) -> Response {
    let is_account_read =
        request.method() == Method::GET && request.uri().path() == ACCOUNTS;
    let response = next.run(request).await;
    if !is_account_read {
        return response;
    }

    let stall = lock_stalls(&stalls).pop_front();
    let Some(stall) = stall else {
        return response;
    };
    let (parts, body) = response.into_parts();
    let body_bytes = to_bytes(body, BODY_LIMIT).await.unwrap_or_default();
    tokio::time::sleep(stall).await;
    Response::from_parts(parts, Body::from(body_bytes))
}
