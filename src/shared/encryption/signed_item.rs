use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::canonical_message::{encode_canonical_message, encode_timestamp};
use super::identity::{DeviceIdentity, device_id_for, verify_signature};
use super::security_error::SecurityError;
use crate::ids::DeviceId;

const SMALLEST_STEP: TimeDelta = TimeDelta::milliseconds(1);
const MOST_CLOCK_DIFFERENCE: TimeDelta = TimeDelta::days(1);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemProof {
    pub signed_by: DeviceId,
    pub signed_at: DateTime<Utc>,
    pub signature: Vec<u8>,
}

pub trait SignedItem {
    type Statement: Serialize;

    const DOMAIN: &'static str;

    fn id(&self) -> Uuid;

    fn statement(&self) -> Self::Statement;

    fn proof(&self) -> Option<&ItemProof>;
}

pub fn prove_item<Item: SignedItem>(
    identity: &DeviceIdentity,
    item: &Item,
    now: DateTime<Utc>,
) -> Result<ItemProof, SecurityError> {
    let earlier = item
        .proof()
        .map(|earlier| earlier.signed_at)
        .filter(|earlier| !is_ahead(*earlier, now));
    let signed_at = match earlier {
        Some(earlier) => now.max(earlier + SMALLEST_STEP),
        None => now,
    };
    let message = encode_item(item, signed_at)?;
    Ok(ItemProof {
        signed_by: identity.device_id(),
        signed_at,
        signature: identity.sign(&message),
    })
}

pub fn verify_item<Item: SignedItem>(
    item: &Item,
    proof: &ItemProof,
    signer_key: &[u8],
) -> Result<(), SecurityError> {
    if device_id_for(signer_key) != proof.signed_by {
        return Err(SecurityError::SignerMismatch);
    }
    if is_ahead(proof.signed_at, Utc::now()) {
        return Err(SecurityError::SignedAhead);
    }
    let message = encode_item(item, proof.signed_at)?;
    verify_signature(signer_key, &message, &proof.signature)
}

fn encode_item<Item: SignedItem>(
    item: &Item,
    signed_at: DateTime<Utc>,
) -> Result<Vec<u8>, SecurityError> {
    let id = item.id();
    let statement = serde_json::to_vec(&item.statement())?;
    let parts = [
        id.as_bytes().as_slice(),
        &encode_timestamp(signed_at),
        &statement,
    ];
    Ok(encode_canonical_message(Item::DOMAIN, &parts))
}

fn is_ahead(signed_at: DateTime<Utc>, now: DateTime<Utc>) -> bool {
    signed_at.signed_duration_since(now) > MOST_CLOCK_DIFFERENCE
}
