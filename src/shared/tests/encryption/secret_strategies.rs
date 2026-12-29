use agon_shared::encryption::{IDENTITY_SECRET_LENGTH, KEY_LENGTH};
use chrono::{DateTime, TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;

const MAXIMUM_MESSAGE_LENGTH: usize = 512;
const LATEST_TEST_SECOND: i64 = 4_102_444_800;
const NANOSECONDS_PER_SECOND: u32 = 1_000_000_000;
const SHORT_TEXT_PATTERN: &str = "[a-z0-9/-]{1,16}";
const BITS_PER_BYTE: u8 = 8;

pub fn secret_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), IDENTITY_SECRET_LENGTH)
}

pub fn distinct_secrets_strategy() -> impl Strategy<Value = (Vec<u8>, Vec<u8>)>
{
    (secret_strategy(), secret_strategy()).prop_filter(
        "both secret halves must differ",
        |(first, second)| {
            let (first_signing, first_sealing) = first.split_at(KEY_LENGTH);
            let (second_signing, second_sealing) = second.split_at(KEY_LENGTH);
            first_signing != second_signing && first_sealing != second_sealing
        },
    )
}

pub fn message_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..MAXIMUM_MESSAGE_LENGTH)
}

pub fn non_empty_message_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 1..MAXIMUM_MESSAGE_LENGTH)
}

pub fn flip_bit(bytes: &[u8], position: usize, bit: u8) -> Vec<u8> {
    let mut flipped = bytes.to_vec();
    let flipped_position = position % flipped.len();
    flipped[flipped_position] ^= 1 << (bit % BITS_PER_BYTE);
    flipped
}

pub fn moment_strategy() -> impl Strategy<Value = DateTime<Utc>> {
    (0..LATEST_TEST_SECOND, 0..NANOSECONDS_PER_SECOND).prop_map(
        |(seconds, nanoseconds)| {
            let whole_seconds = TimeDelta::seconds(seconds);
            let fraction = TimeDelta::nanoseconds(i64::from(nanoseconds));
            DateTime::UNIX_EPOCH + whole_seconds + fraction
        },
    )
}

pub fn short_text_strategy() -> impl Strategy<Value = String> {
    SHORT_TEXT_PATTERN
}
