use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard};

use agon_modules::workspaces::{WorkspaceServer, answer_requests};
use agon_shared::answering::{
    AuthenticatedDevice, RequestBodies, ServerDesk, ServerError, TrustedSender,
};
use agon_shared::changes::{Change, ChangeEffect};
use agon_shared::encryption::{
    DeviceIdentity, RequestNonce, RequestReceiver, RequestSignature,
    sign_request,
};
use agon_shared::ids::DeviceId;
use agon_shared::wire::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use axum::Extension;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tower::ServiceExt;

use super::account::Account;

pub const SERVER_ADDRESS: &str = "https://agon.example";
const TODAY_SECONDS: i64 = 1_790_000_000;
const LONGEST_ANSWER: usize = 1024 * 1024;

#[derive(Debug)]
pub struct Answer {
    pub status: StatusCode,
    pub body: Vec<u8>,
}

impl Answer {
    pub fn read<Value: DeserializeOwned>(&self) -> Value {
        serde_json::from_slice(&self.body).expect("the answer is readable")
    }
}

#[derive(Debug)]
pub struct MadeUpServer {
    account: Mutex<Account>,
    bodies: RequestBodies,
    used_nonces: Mutex<BTreeSet<RequestNonce>>,
    records: Mutex<Vec<String>>,
}

impl MadeUpServer {
    pub fn with(account: Account) -> Arc<Self> {
        Arc::new(Self {
            account: Mutex::new(account),
            bodies: RequestBodies::default(),
            used_nonces: Mutex::default(),
            records: Mutex::default(),
        })
    }

    pub fn account(&self) -> Account {
        self.lock().clone()
    }

    pub fn records(&self) -> Vec<String> {
        self.records.lock().expect("no test panics with it").clone()
    }

    fn lock(&self) -> MutexGuard<'_, Account> {
        self.account.lock().expect("no test panics with it")
    }

    pub fn ask(
        self: &Arc<Self>,
        sender: &DeviceIdentity,
        method: &Method,
        path: &str,
        body: &impl Serialize,
    ) -> Answer {
        let body = serde_json::to_vec(body).expect("made-up data encodes");
        let signature = sign_request(
            sender,
            &RequestReceiver::WebServer,
            method.as_str(),
            path,
            self.now(),
            &body,
        );
        let signature = signature.expect("the random source works");
        self.send(method, path, body, Some(&signature))
    }

    pub fn send(
        self: &Arc<Self>,
        method: &Method,
        path: &str,
        body: Vec<u8>,
        signature: Option<&RequestSignature>,
    ) -> Answer {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(signature) = signature {
            let values = signature.to_header_values();
            request = request
                .header(DEVICE_HEADER, values.device_id)
                .header(TIMESTAMP_HEADER, values.timestamp)
                .header(NONCE_HEADER, values.nonce)
                .header(BODY_HASH_HEADER, values.body_hash)
                .header(SIGNATURE_HEADER, values.signature);
        }
        let request = request.body(Body::from(body)).expect("it is complete");
        let router = answer_requests::<Self>()
            .layer(Extension(RequestReceiver::WebServer))
            .with_state(Arc::clone(self));
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("the test runtime starts");
        runtime.block_on(async {
            let answer = router.oneshot(request).await.expect("it answers");
            let status = answer.status();
            let body = to_bytes(answer.into_body(), LONGEST_ANSWER).await;
            Answer {
                status,
                body: body.expect("the answer is short").to_vec(),
            }
        })
    }
}

impl ServerDesk for MadeUpServer {
    type State = Account;

    fn now(&self) -> DateTime<Utc> {
        DateTime::from_timestamp(TODAY_SECONDS, 0).expect("it is a time")
    }

    fn request_bodies(&self) -> &RequestBodies {
        &self.bodies
    }

    fn find_trusted_sender(
        &self,
        sender: &DeviceId,
    ) -> Result<TrustedSender, ServerError> {
        let account = self.lock();
        let device = account
            .devices
            .get(sender)
            .ok_or(ServerError::Unauthenticated("not paired"))?;
        if device.is_revoked {
            return Err(ServerError::Forbidden("revoked"));
        }
        Ok(TrustedSender {
            device: AuthenticatedDevice {
                device_id: sender.clone(),
                is_client: device.is_client,
                is_runner: device.is_runner,
            },
            signing_public_key: device.signing_public_key.clone(),
        })
    }

    fn admit_request(
        &self,
        signature: &RequestSignature,
        _now: DateTime<Utc>,
    ) -> Result<(), ServerError> {
        let mut nonces = self.used_nonces.lock().expect("no test panics");
        if nonces.insert(signature.nonce) {
            return Ok(());
        }
        Err(ServerError::Unauthenticated("sent twice"))
    }

    fn read<Output>(
        &self,
        reader: impl FnOnce(&Account) -> Result<Output, ServerError>,
    ) -> Result<Output, ServerError> {
        reader(&self.lock())
    }

    fn apply<Outcome>(
        &self,
        _acting_device: &DeviceId,
        change: impl FnOnce(
            &mut Account,
            DateTime<Utc>,
        ) -> Result<Change<Outcome>, ServerError>,
    ) -> Result<Outcome, ServerError> {
        let mut account = self.lock();
        let mut draft = account.clone();
        let applied = change(&mut draft, self.now())?;
        if let ChangeEffect::Recorded(record) = applied.effect {
            let mut records = self.records.lock().expect("no test panics");
            records.push(record.event_text);
        }
        *account = draft;
        Ok(applied.outcome)
    }
}

impl WorkspaceServer for MadeUpServer {
    fn public_address(&self) -> &str {
        SERVER_ADDRESS
    }
}
