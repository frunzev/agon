use std::time::Duration;

use agon_shared::encryption::RequestHeaderValues;
use agon_shared::wire::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use axum::http::Method;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::stream_caller::{HEALTHY_ANSWER_START, begin_serving};
use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::test_client::{
    TestServer, sign_headers,
};
use crate::support::server_properties::upload_steps::build_paused_runtime;
use agon_modules::devices::{EVENTS, EventsResponse};

const CALLER_CASES: u32 = 8;

fn write_question(path: &str, headers: &RequestHeaderValues) -> String {
    let lines = [
        format!("GET {path} HTTP/1.1"),
        "host: a".to_owned(),
        "connection: close".to_owned(),
        format!("{DEVICE_HEADER}: {}", headers.device_id),
        format!("{TIMESTAMP_HEADER}: {}", headers.timestamp),
        format!("{NONCE_HEADER}: {}", headers.nonce),
        format!("{BODY_HASH_HEADER}: {}", headers.body_hash),
        format!("{SIGNATURE_HEADER}: {}", headers.signature),
    ];
    format!("{}\r\n\r\n", lines.join("\r\n"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CALLER_CASES))]

    #[test]
    fn test_serve_stream_property_a_caller_done_sending_is_answered(
        answer_seconds in 1..30_u64,
    ) {
        let answer_time = Duration::from_secs(answer_seconds);
        let test = TestServer::start_with_long_poll_timeout(answer_time);

        let answer = build_paused_runtime()?.block_on(async {
            let account = create_account(&test).await;
            let owner = &account.owner;
            let events = test.get(owner, &format!("{EVENTS}?after=0")).await;
            let latest_event = events.json::<EventsResponse>().latest_sequence;
            let path = format!("{EVENTS}?after={latest_event}");
            let headers =
                sign_headers(owner, &Method::GET, &path, &[], test.now());

            let mut caller = begin_serving(&test);
            let question = write_question(&path, &headers);
            caller.write_all(question.as_bytes()).await?;
            caller.shutdown().await?;

            let mut answer = Vec::new();
            caller.read_to_end(&mut answer).await?;
            Ok::<_, std::io::Error>(answer)
        })?;

        prop_assert!(answer.starts_with(HEALTHY_ANSWER_START));
    }
}
