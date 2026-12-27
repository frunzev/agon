use std::time::{SystemTime, UNIX_EPOCH};

use chacha20poly1305::aead::Aead;
use chacha20poly1305::{Key, KeyInit, XChaCha20Poly1305, XNonce};
use orchestration_security::error::SecurityError;
use orchestration_security::random_source::random_bytes;

use crate::endpoint_keys::{DOOR_KEY_LENGTH, DoorKey};
use crate::peer_error::PeerError;

const TIME_LENGTH: usize = 8;
const RANDOM_LENGTH: usize = 6;
const HEAD_LENGTH: usize = TIME_LENGTH + RANDOM_LENGTH;
const NONCE_LENGTH: usize = 24;
const TAG_LENGTH: usize = 16;

pub const SEAL_LENGTH: usize = HEAD_LENGTH + TAG_LENGTH;

pub type SendTime = u64;

pub(crate) const SECOND: SendTime = 1_000_000_000;

pub fn read_clock() -> Result<SendTime, PeerError> {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH)?;
    let whole_seconds = since_epoch.as_secs() * SECOND;
    Ok(whole_seconds + u64::from(since_epoch.subsec_nanos()))
}

pub fn seal_datagram(
    key: &DoorKey,
    sent_at: SendTime,
    contents: &[u8],
) -> Result<Vec<u8>, PeerError> {
    let random = random_bytes::<RANDOM_LENGTH>()?;
    let mut head = [0; HEAD_LENGTH];
    head[..TIME_LENGTH].copy_from_slice(&sent_at.to_be_bytes());
    head[TIME_LENGTH..].copy_from_slice(random.as_slice());

    let sealed_contents = build_cipher(key)
        .encrypt(&build_nonce(&head), contents)
        .map_err(|_| SecurityError::EncryptionFailed)?;
    Ok([head.as_slice(), &sealed_contents].concat())
}

#[must_use]
pub fn read_send_time(datagram: &[u8]) -> Option<SendTime> {
    let time_bytes = datagram.first_chunk::<TIME_LENGTH>()?;
    Some(SendTime::from_be_bytes(*time_bytes))
}

#[must_use]
pub fn open_datagram(key: &DoorKey, datagram: &[u8]) -> Option<Vec<u8>> {
    let (head, sealed_contents) =
        datagram.split_first_chunk::<HEAD_LENGTH>()?;
    build_cipher(key)
        .decrypt(&build_nonce(head), sealed_contents)
        .ok()
}

fn build_cipher(key: &DoorKey) -> XChaCha20Poly1305 {
    let key_bytes: &[u8; DOOR_KEY_LENGTH] = key;
    let cipher_key: &Key = key_bytes.into();
    XChaCha20Poly1305::new(cipher_key)
}

fn build_nonce(head: &[u8; HEAD_LENGTH]) -> XNonce {
    let mut nonce = [0; NONCE_LENGTH];
    nonce[..HEAD_LENGTH].copy_from_slice(head);
    XNonce::from(nonce)
}
