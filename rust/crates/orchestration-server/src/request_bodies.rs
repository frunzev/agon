use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use axum::body::{Body, Bytes, HttpBody, to_bytes};
use orchestration_core::identifiers::DeviceId;
use tokio::sync::{Semaphore, SemaphorePermit};
use tokio::time::timeout;

use crate::error::ServerError;

const LARGEST_BODY_BYTES: usize = 16 * 1024 * 1024;
const SMALL_BODY_BYTES: usize = 64 * 1024;
const LARGE_BODIES_AT_ONCE: usize = 4;
const LARGE_BODIES_PER_DEVICE: usize = 1;
const SMALL_BODIES_PER_DEVICE: usize = 16;
const UNSIGNED_BODIES_AT_ONCE: usize = 16;
const LONGEST_UNSIGNED_ARRIVAL: Duration = Duration::from_secs(10);
const SILENCE_LIMIT: Duration = Duration::from_secs(60);
const SLOWEST_BYTES_PER_SECOND: u64 = 16 * 1024;
const CLOSED_PLACES: &str = "the server takes in no more requests";

#[derive(Debug)]
pub(crate) struct RequestBodies {
    unsigned_places: Semaphore,
    large_places: Semaphore,
    places_of_devices: Mutex<BTreeMap<DeviceId, Arc<PlacesOfDevice>>>,
}

#[derive(Debug)]
struct PlacesOfDevice {
    small: Semaphore,
    large: Semaphore,
}

impl Default for RequestBodies {
    fn default() -> Self {
        Self {
            unsigned_places: Semaphore::new(UNSIGNED_BODIES_AT_ONCE),
            large_places: Semaphore::new(LARGE_BODIES_AT_ONCE),
            places_of_devices: Mutex::default(),
        }
    }
}

impl Default for PlacesOfDevice {
    fn default() -> Self {
        Self {
            small: Semaphore::new(SMALL_BODIES_PER_DEVICE),
            large: Semaphore::new(LARGE_BODIES_PER_DEVICE),
        }
    }
}

impl RequestBodies {
    pub(crate) async fn read_unsigned(
        &self,
        body: Body,
    ) -> Result<Bytes, ServerError> {
        measure_body(&body, SMALL_BODY_BYTES)?;
        let arrival = async {
            let _place = take_place(&self.unsigned_places).await?;
            read_whole(body, SMALL_BODY_BYTES).await
        };
        finish_in_time(arrival, LONGEST_UNSIGNED_ARRIVAL).await
    }

    pub(crate) async fn read_signed(
        &self,
        sender: &DeviceId,
        body: Body,
        signature_lifetime: Duration,
    ) -> Result<Bytes, ServerError> {
        let announced_length = measure_body(&body, LARGEST_BODY_BYTES)?;
        let whole_seconds = announced_length / SLOWEST_BYTES_PER_SECOND;
        let longest_time = SILENCE_LIMIT + Duration::from_secs(whole_seconds);

        let arrival = self.read_in_turn(sender, body, announced_length);
        finish_in_time(arrival, longest_time.min(signature_lifetime)).await
    }

    async fn read_in_turn(
        &self,
        sender: &DeviceId,
        body: Body,
        announced_length: u64,
    ) -> Result<Bytes, ServerError> {
        let places_of_sender = self.places_of(sender);
        if announced_length <= SMALL_BODY_BYTES as u64 {
            let _place = take_place(&places_of_sender.small).await?;
            return read_whole(body, LARGEST_BODY_BYTES).await;
        }
        let _own_place = take_place(&places_of_sender.large).await?;
        let _shared_place = take_place(&self.large_places).await?;
        read_whole(body, LARGEST_BODY_BYTES).await
    }

    fn places_of(&self, sender: &DeviceId) -> Arc<PlacesOfDevice> {
        let mut places_of_devices = self
            .places_of_devices
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        Arc::clone(places_of_devices.entry(sender.clone()).or_default())
    }
}

async fn take_place(
    places: &Semaphore,
) -> Result<SemaphorePermit<'_>, ServerError> {
    let place = places.acquire().await;
    place.map_err(|_| ServerError::Internal(CLOSED_PLACES))
}

fn measure_body(body: &Body, longest_body: usize) -> Result<u64, ServerError> {
    let longest_body = longest_body as u64;
    let announced_length = body.size_hint().upper().unwrap_or(longest_body);
    if announced_length > longest_body {
        return Err(refuse("the request body is too large"));
    }
    Ok(announced_length)
}

async fn read_whole(
    body: Body,
    longest_body: usize,
) -> Result<Bytes, ServerError> {
    to_bytes(body, longest_body)
        .await
        .map_err(|_| refuse("the request body is unreadable"))
}

async fn finish_in_time(
    arrival: impl Future<Output = Result<Bytes, ServerError>>,
    longest_time: Duration,
) -> Result<Bytes, ServerError> {
    timeout(longest_time, arrival)
        .await
        .map_err(|_| refuse("the request body did not arrive in time"))?
}

fn refuse(reason: &str) -> ServerError {
    ServerError::Invalid(reason.to_owned())
}
