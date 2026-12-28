use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use orchestration_core::identifiers::DeviceId;
use orchestration_security::request_signing::{
    REQUEST_TIMESTAMP_WINDOW, RequestSignature,
};

use crate::error::ServerError;

const LONGEST_VALIDITY: Duration = Duration::from_secs(600);

pub type Presence = BTreeMap<DeviceId, DateTime<Utc>>;
pub type CountedRequests = BTreeMap<DeviceId, BTreeSet<String>>;

type RequestKey = (DeviceId, String);

#[derive(Debug, Default)]
pub struct RequestLedger {
    presence: Presence,
    working_runners: Presence,
    counted_at: BTreeMap<RequestKey, Instant>,
}

impl RequestLedger {
    pub fn admit(
        &mut self,
        request_signature: &RequestSignature,
        now: DateTime<Utc>,
    ) -> Result<(), ServerError> {
        let oldest_allowed_timestamp = now - REQUEST_TIMESTAMP_WINDOW;
        if request_signature.timestamp < oldest_allowed_timestamp {
            return Err(ServerError::Unauthenticated(
                "the request arrived too late",
            ));
        }
        self.counted_at.retain(|_request, counted_at| {
            counted_at.elapsed() <= LONGEST_VALIDITY
        });
        let device_id = &request_signature.device_id;
        let nonce = request_signature.to_header_values().nonce;
        let request = (device_id.clone(), nonce);
        if self.counted_at.contains_key(&request) {
            return Err(ServerError::Unauthenticated(
                "the request was already used",
            ));
        }

        self.counted_at.insert(request, Instant::now());
        self.presence.insert(device_id.clone(), now);
        Ok(())
    }

    pub fn remember(&mut self, counted_requests: &CountedRequests) {
        for (device_id, nonces) in counted_requests {
            for nonce in nonces {
                let request = (device_id.clone(), nonce.clone());
                self.counted_at.entry(request).or_insert_with(Instant::now);
            }
        }
    }

    pub fn counted_requests(&self) -> CountedRequests {
        let mut counted_requests = CountedRequests::new();
        for (device_id, nonce) in self.counted_at.keys() {
            let nonces =
                counted_requests.entry(device_id.clone()).or_default();
            nonces.insert(nonce.clone());
        }
        counted_requests
    }

    pub fn presence(&self) -> Presence {
        self.presence.clone()
    }

    pub fn note_working_runner(
        &mut self,
        runner_id: &DeviceId,
        now: DateTime<Utc>,
    ) {
        self.working_runners.insert(runner_id.clone(), now);
    }

    pub fn working_runners(&self) -> Presence {
        self.working_runners.clone()
    }
}
