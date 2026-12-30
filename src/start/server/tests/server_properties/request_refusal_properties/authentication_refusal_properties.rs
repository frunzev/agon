use agon_modules::projects::PROJECTS;
use agon_shared::encryption::RequestHeaderValues;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;

use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on, sign_headers,
};

const REFUSAL_CASES: u32 = 6;
const OVERSIZED_BODY_CASES: u32 = 2;
const LARGEST_BODY_BYTES: usize = 16 * 1024 * 1024;
const MOST_EXTRA_BYTES: usize = 64;
const MALFORMED_VALUE_PATTERN: &str = "[g-z]{1,40}";

#[derive(Clone, Copy, Debug)]
enum SigningHeader {
    Timestamp,
    Nonce,
    BodyHash,
    Signature,
}

fn any_signing_header() -> impl Strategy<Value = SigningHeader> {
    prop_oneof![
        Just(SigningHeader::Timestamp),
        Just(SigningHeader::Nonce),
        Just(SigningHeader::BodyHash),
        Just(SigningHeader::Signature),
    ]
}

fn replace_header(
    header_values: RequestHeaderValues,
    header: SigningHeader,
    value: String,
) -> RequestHeaderValues {
    match header {
        SigningHeader::Timestamp => RequestHeaderValues {
            timestamp: value,
            ..header_values
        },
        SigningHeader::Nonce => RequestHeaderValues {
            nonce: value,
            ..header_values
        },
        SigningHeader::BodyHash => RequestHeaderValues {
            body_hash: value,
            ..header_values
        },
        SigningHeader::Signature => RequestHeaderValues {
            signature: value,
            ..header_values
        },
    }
}

fn send_with_malformed_header(
    header: SigningHeader,
    value: String,
) -> TestResponse {
    let test = TestServer::start();
    block_on(async {
        let account = create_account(&test).await;
        let signed = sign_headers(
            &account.owner,
            &Method::GET,
            PROJECTS,
            &[],
            test.now(),
        );
        let malformed = replace_header(signed, header, value);
        test.send_with_headers(Method::GET, PROJECTS, Vec::new(), &malformed)
            .await
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_authenticate_property_a_malformed_signing_header_is_rejected(
        header in any_signing_header(),
        value in MALFORMED_VALUE_PATTERN,
    ) {
        let response = send_with_malformed_header(header, value);

        prop_assert_eq!(response.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(
            response.error_message(),
            "a signing header is malformed"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(OVERSIZED_BODY_CASES))]

    #[test]
    fn test_from_request_property_a_signed_oversized_body_is_refused(
        extra_bytes in 1..=MOST_EXTRA_BYTES,
    ) {
        let test = TestServer::start();
        let body = vec![b' '; LARGEST_BODY_BYTES + extra_bytes];

        let response = block_on(async {
            let account = create_account(&test).await;
            test.send_signed(&account.owner, Method::POST, PROJECTS, body)
                .await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "the request body is too large"
        );
    }
}
