use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::{Duration, Instant};

use agon_shared::answering::ServerError;
use agon_shared::encryption::{REQUEST_TIMESTAMP_WINDOW, RequestSignature};
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};

pub const MOST_COUNTED_REQUESTS: usize = 60_000;
const LONGEST_VALIDITY: Duration = Duration::from_secs(600);

pub type Presence = BTreeMap<DeviceId, DateTime<Utc>>;
pub type CountedRequests = BTreeMap<DeviceId, BTreeSet<String>>;

#[derive(Debug)]
struct CountedRequest {
    device_id: DeviceId,
    nonce: String,
    counted_at: Instant,
}

#[derive(Debug, Default)]
pub struct RequestLedger {
    presence: Presence,
    working_runners: Presence,
    counted: CountedRequests,
    oldest_first: VecDeque<CountedRequest>,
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
        self.forget_outdated();
        let device_id = &request_signature.device_id;
        let nonce = request_signature.to_header_values().nonce;
        let counted = self.counted.get(device_id);
        if counted.is_some_and(|nonces| nonces.contains(&nonce)) {
            return Err(ServerError::Unauthenticated(
                "the request was already used",
            ));
        }
        if counted.is_some_and(|nonces| nonces.len() >= MOST_COUNTED_REQUESTS)
        {
            return Err(ServerError::TooManyRequests);
        }

        self.count(device_id, nonce);
        self.presence.insert(device_id.clone(), now);
        Ok(())
    }

    pub fn remember(&mut self, counted_requests: &CountedRequests) {
        for (device_id, nonces) in counted_requests {
            for nonce in nonces {
                self.count(device_id, nonce.clone());
            }
        }
    }

    fn count(&mut self, device_id: &DeviceId, nonce: String) {
        let nonces = self.counted.entry(device_id.clone()).or_default();
        if nonces.insert(nonce.clone()) {
            self.oldest_first.push_back(CountedRequest {
                device_id: device_id.clone(),
                nonce,
                counted_at: Instant::now(),
            });
        }
    }

    fn forget_outdated(&mut self) {
        let is_outdated = |oldest: &CountedRequest| {
            oldest.counted_at.elapsed() > LONGEST_VALIDITY
        };
        while self.oldest_first.front().is_some_and(is_outdated)
            && let Some(outdated) = self.oldest_first.pop_front()
        {
            if let Some(nonces) = self.counted.get_mut(&outdated.device_id) {
                nonces.remove(&outdated.nonce);
                if nonces.is_empty() {
                    self.counted.remove(&outdated.device_id);
                }
            }
        }
    }

    pub fn counted_requests(&self) -> CountedRequests {
        self.counted.clone()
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
