use std::future::pending;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use orchestration_api::routes::DEVICES;
use orchestration_server::SystemClock;

use crate::support::tampering_server::TamperingServer;

const UNREADABLE_ANSWER: &str = "no device list";

#[derive(Clone, Debug)]
pub enum DeviceListTrouble {
    NoAnswer,
    Refusal(String),
    UnreadableAnswer,
}

type SharedTrouble = Arc<Mutex<Option<DeviceListTrouble>>>;
pub type DoubtfulServer = TamperingServer<SharedTrouble>;

impl DoubtfulServer {
    pub fn start() -> Result<Self, String> {
        let trouble = SharedTrouble::default();
        let doubting =
            from_fn_with_state(Arc::clone(&trouble), answer_with_trouble);
        let clock = Arc::new(SystemClock);
        Self::serve(trouble, clock, |router| router.layer(doubting))
    }

    pub fn trouble_the_device_list(&self, trouble: DeviceListTrouble) {
        *lock_trouble(&self.tampering) = Some(trouble);
    }

    pub fn list_devices_again(&self) {
        *lock_trouble(&self.tampering) = None;
    }
}

async fn answer_with_trouble(
    State(shared_trouble): State<SharedTrouble>,
    request: Request,
    next: Next,
) -> Response {
    let lists_devices =
        request.method() == Method::GET && request.uri().path() == DEVICES;
    let trouble = lock_trouble(&shared_trouble).clone();
    match trouble.filter(|_| lists_devices) {
        None => next.run(request).await,
        Some(DeviceListTrouble::NoAnswer) => pending().await,
        Some(DeviceListTrouble::Refusal(text)) => {
            (StatusCode::BAD_GATEWAY, text).into_response()
        }
        Some(DeviceListTrouble::UnreadableAnswer) => {
            UNREADABLE_ANSWER.into_response()
        }
    }
}

fn lock_trouble(
    shared_trouble: &SharedTrouble,
) -> MutexGuard<'_, Option<DeviceListTrouble>> {
    shared_trouble
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}
