use chrono::{DateTime, TimeDelta, Utc};
use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::request_signing::{
    RequestHeaderValues, RequestSignature, sign_request, verify_request,
};
use proptest::prelude::*;

use crate::signer_support::{SAMPLE_RECEIVER, SampleSigner, open_signer};
use crate::support::{
    distinct_secrets_strategy, flip_bit, message_strategy, moment_strategy,
    non_empty_message_strategy, secret_strategy, short_text_strategy,
};

const METHOD_PATTERN: &str = "GET|POST|PUT|PATCH|DELETE";
const SAMPLE_METHOD: &str = "POST";
const SAMPLE_PATH: &str = "/runs";
const WINDOW_NANOSECONDS: i64 = 300_000_000_000;
const LONGEST_TEST_DELAY_NANOSECONDS: i64 = 1_000_000_000_000_000;
const SAMPLE_NONCE_TEXT: &str = "000102030405060708090a0b0c0d0e0f";
const SAMPLE_BODY_HASH_TEXT: &str = "000102030405060708090a0b0c0d0e0f\
     000102030405060708090a0b0c0d0e0f";

fn sign_sample_request(
    signer: &SampleSigner,
    timestamp: DateTime<Utc>,
    body: &[u8],
) -> Result<RequestSignature, SecurityError> {
    sign_request(
        &signer.identity,
        &SAMPLE_RECEIVER,
        SAMPLE_METHOD,
        SAMPLE_PATH,
        timestamp,
        body,
    )
}

fn verify_sample_request(
    signature: &RequestSignature,
    signer_key: &[u8],
    now: DateTime<Utc>,
) -> Result<(), SecurityError> {
    verify_request(
        signature,
        signer_key,
        &SAMPLE_RECEIVER,
        SAMPLE_METHOD,
        SAMPLE_PATH,
        now,
    )
}

proptest! {
    #[test]
    fn test_sign_request_property_verifies_inside_five_minute_window(
        secret in secret_strategy(),
        method in METHOD_PATTERN,
        path in short_text_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
        offset in -WINDOW_NANOSECONDS..=WINDOW_NANOSECONDS,
    ) {
        let signer = open_signer(&secret)?;
        let now = timestamp + TimeDelta::nanoseconds(offset);

        let signature = sign_request(
            &signer.identity,
            &SAMPLE_RECEIVER,
            &method,
            &path,
            timestamp,
            &body,
        )?;

        prop_assert_eq!(&signature.device_id, &signer.identity.device_id());
        prop_assert_eq!(signature.timestamp, timestamp);
        let verification = verify_request(
            &signature,
            &signer.signer_key,
            &SAMPLE_RECEIVER,
            &method,
            &path,
            now,
        );
        prop_assert_eq!(verification, Ok(()));
    }

    #[test]
    fn test_verify_request_property_rejects_timestamps_older_than_window(
        secret in secret_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
        delay in WINDOW_NANOSECONDS + 1..LONGEST_TEST_DELAY_NANOSECONDS,
    ) {
        let signer = open_signer(&secret)?;
        let signature = sign_sample_request(&signer, timestamp, &body)?;
        let now = timestamp + TimeDelta::nanoseconds(delay);

        let verification =
            verify_sample_request(&signature, &signer.signer_key, now);

        let expected = Err(SecurityError::RequestTimestampOutsideWindow);
        prop_assert_eq!(verification, expected);
    }

    #[test]
    fn test_verify_request_property_rejects_timestamps_ahead_of_window(
        secret in secret_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
        lead in WINDOW_NANOSECONDS + 1..LONGEST_TEST_DELAY_NANOSECONDS,
    ) {
        let signer = open_signer(&secret)?;
        let signature = sign_sample_request(&signer, timestamp, &body)?;
        let now = timestamp - TimeDelta::nanoseconds(lead);

        let verification =
            verify_sample_request(&signature, &signer.signer_key, now);

        let expected = Err(SecurityError::RequestTimestampOutsideWindow);
        prop_assert_eq!(verification, expected);
    }

    #[test]
    fn test_covers_body_property_only_the_signed_body_fits(
        secret in secret_strategy(),
        body in non_empty_message_strategy(),
        timestamp in moment_strategy(),
        position in any::<usize>(),
        bit in any::<u8>(),
    ) {
        let signer = open_signer(&secret)?;
        let signature = sign_sample_request(&signer, timestamp, &body)?;
        let tampered_body = flip_bit(&body, position, bit);
        let cut_body = &body[..position % body.len()];

        prop_assert!(signature.covers_body(&body));
        prop_assert!(!signature.covers_body(&tampered_body));
        prop_assert!(!signature.covers_body(cut_body));
    }

    #[test]
    fn test_verify_request_property_a_changed_body_hash_fails(
        secret in secret_strategy(),
        body in message_strategy(),
        other_body in message_strategy(),
        timestamp in moment_strategy(),
    ) {
        prop_assume!(body != other_body);
        let signer = open_signer(&secret)?;
        let mut signature = sign_sample_request(&signer, timestamp, &body)?;
        let other_signature =
            sign_sample_request(&signer, timestamp, &other_body)?;

        signature.body_hash = other_signature.body_hash;

        let verification = verify_sample_request(
            &signature,
            &signer.signer_key,
            timestamp,
        );
        prop_assert!(signature.covers_body(&other_body));
        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_from_header_values_property_rejects_malformed_body_hashes(
        secret in secret_strategy(),
        timestamp in moment_strategy(),
        body_hash_text in prop_oneof![
            "[0-9a-f]{0,62}",
            "[0-9a-f]{66,70}",
            "[g-z]{64}",
        ],
    ) {
        let signer = open_signer(&secret)?;
        let signature = sign_sample_request(&signer, timestamp, &[])?;
        let mut header_values = signature.to_header_values();

        header_values.body_hash = body_hash_text;

        let restored = RequestSignature::from_header_values(&header_values);
        prop_assert_eq!(restored, Err(SecurityError::MalformedRequestHeader));
    }

    #[test]
    fn test_verify_request_property_changed_method_or_path_fails(
        secret in secret_strategy(),
        method in METHOD_PATTERN,
        path in short_text_strategy(),
        other_method in METHOD_PATTERN,
        other_path in short_text_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
    ) {
        prop_assume!(method != other_method || path != other_path);
        let signer = open_signer(&secret)?;
        let signature = sign_request(
            &signer.identity,
            &SAMPLE_RECEIVER,
            &method,
            &path,
            timestamp,
            &body,
        )?;

        let verification = verify_request(
            &signature,
            &signer.signer_key,
            &SAMPLE_RECEIVER,
            &other_method,
            &other_path,
            timestamp,
        );

        prop_assert_eq!(verification, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_request_property_other_signer_key_fails(
        (signer_secret, other_secret) in distinct_secrets_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
    ) {
        let signer = DeviceIdentity::from_secret_bytes(&signer_secret)?;
        let other = DeviceIdentity::from_secret_bytes(&other_secret)?;
        let other_key = other.public_identity().signing_public_key;
        let signature = sign_request(
            &signer,
            &SAMPLE_RECEIVER,
            SAMPLE_METHOD,
            SAMPLE_PATH,
            timestamp,
            &body,
        )?;

        let verification =
            verify_sample_request(&signature, &other_key, timestamp);

        prop_assert_eq!(verification, Err(SecurityError::SignerMismatch));
    }

    #[test]
    fn test_to_header_values_property_round_trips_through_from_header_values(
        secret in secret_strategy(),
        body in message_strategy(),
        timestamp in moment_strategy(),
    ) {
        let signer = open_signer(&secret)?;
        let signature = sign_sample_request(&signer, timestamp, &body)?;

        let header_values = signature.to_header_values();

        let restored = RequestSignature::from_header_values(&header_values)?;
        prop_assert_eq!(restored, signature);
    }

    #[test]
    fn test_from_header_values_property_rejects_non_hex_signature(
        device_id in short_text_strategy(),
        timestamp in moment_strategy(),
        signature_text in "[g-zG-Z]{1,128}",
    ) {
        let header_values = RequestHeaderValues {
            device_id,
            timestamp: timestamp.to_rfc3339(),
            nonce: SAMPLE_NONCE_TEXT.to_owned(),
            body_hash: SAMPLE_BODY_HASH_TEXT.to_owned(),
            signature: signature_text,
        };

        let restored = RequestSignature::from_header_values(&header_values);

        let expected = Err(SecurityError::MalformedRequestHeader);
        prop_assert_eq!(restored, expected);
    }

    #[test]
    fn test_from_header_values_property_rejects_malformed_timestamp(
        device_id in short_text_strategy(),
        timestamp_text in "[a-z0-9 :]{0,32}",
    ) {
        let header_values = RequestHeaderValues {
            device_id,
            timestamp: timestamp_text,
            nonce: SAMPLE_NONCE_TEXT.to_owned(),
            body_hash: SAMPLE_BODY_HASH_TEXT.to_owned(),
            signature: String::new(),
        };

        let restored = RequestSignature::from_header_values(&header_values);

        let expected = Err(SecurityError::MalformedRequestHeader);
        prop_assert_eq!(restored, expected);
    }
}
