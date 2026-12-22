use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::{Next, from_fn_with_state};
use axum::response::Response;
use orchestration_api::routes::DEVICES;
use orchestration_server::SystemClock;
use serde_json::{Value, json};

use crate::support::response_rewriting::{
    rewrite_json_response, shift_first_byte,
};
use crate::support::tampering_server::TamperingServer;

const FORGED_DEVICE_ID: &str = "forged-device";
const LATER_PUBLISHED_AT: &str = "2099-01-01T00:00:00Z";

pub type SharedPlan = Arc<Mutex<Option<ForgeryPlan>>>;
pub type ForgingServer = TamperingServer<SharedPlan>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forgery {
    Untouched,
    RemovedAddress,
    ForeignDeviceId,
    ChangedSignature,
    MovedEndpoint,
    LaterPublishing,
}

#[derive(Clone, Debug)]
pub struct ForgeryPlan {
    device_id: String,
    forgery: Forgery,
}

impl ForgingServer {
    pub fn start() -> Result<Self, String> {
        let plan = SharedPlan::default();
        let forging =
            from_fn_with_state(Arc::clone(&plan), forge_device_listing);
        let clock = Arc::new(SystemClock);
        Self::serve(plan, clock, |router| router.layer(forging))
    }

    pub fn forge(&self, device_id: &str, forgery: Forgery) {
        *lock_plan(&self.tampering) = Some(ForgeryPlan {
            device_id: device_id.to_owned(),
            forgery,
        });
    }
}

async fn forge_device_listing(
    State(plan): State<SharedPlan>,
    request: Request,
    next: Next,
) -> Response {
    let is_listing =
        request.method() == Method::GET && request.uri().path() == DEVICES;
    let response = next.run(request).await;
    let chosen_plan = lock_plan(&plan).clone();
    match chosen_plan {
        Some(chosen_plan) if is_listing => {
            let forge_devices =
                |devices: &mut Value| forge_listing(devices, &chosen_plan);
            rewrite_json_response(response, forge_devices).await
        }
        _ => response,
    }
}

fn forge_listing(devices: &mut Value, plan: &ForgeryPlan) {
    if let Some(listed) = devices.as_array_mut() {
        for device in listed {
            if device["id"] == json!(plan.device_id) {
                forge_peer_address(&mut device["peer_address"], plan.forgery);
            }
        }
    }
}

fn forge_peer_address(peer_address: &mut Value, forgery: Forgery) {
    match forgery {
        Forgery::Untouched => {}
        Forgery::RemovedAddress => *peer_address = Value::Null,
        Forgery::ForeignDeviceId => {
            peer_address["device_id"] = json!(FORGED_DEVICE_ID);
        }
        Forgery::ChangedSignature => {
            shift_first_byte(&mut peer_address["signature"]);
        }
        Forgery::MovedEndpoint => {
            let endpoint_key =
                &mut peer_address["address"]["endpoint_public_key"];
            shift_first_byte(endpoint_key);
        }
        Forgery::LaterPublishing => {
            peer_address["published_at"] = json!(LATER_PUBLISHED_AT);
        }
    }
}

fn lock_plan(plan: &SharedPlan) -> MutexGuard<'_, Option<ForgeryPlan>> {
    plan.lock().unwrap_or_else(PoisonError::into_inner)
}
