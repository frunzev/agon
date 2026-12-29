use std::net::Ipv4Addr;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::service_endpoint::{
    APP_SERVER_PROTOCOL_NAME, ServiceEndpoint,
};
use proptest::prelude::*;
use tokio::net::TcpListener;
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep};

use crate::link_properties::link_runtime::{
    build_paused_runtime, build_runtime,
};
use crate::link_properties::own_servers::answer_calls;
use crate::support::link_points::{open_own_door, open_point};
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const ANSWER_CASES: u32 = 24;
const SILENT_LINK_CASES: u32 = 8;
const MOST_SILENT_OR_BACKUP: usize = 4;
const LONGEST_WAIT_FOR_A_SILENT_LINK: Duration = Duration::from_secs(6);
const RETURNING_CASES: u32 = 2;
const ASKED_MILLISECONDS: Range<u64> = 3_500..4_500;
const RETURNED_MILLISECONDS: Range<u64> = 6_000..7_000;
const LATEST_REQUEST_MILLISECONDS: u64 = 12_000;
const MOST_REQUESTS: usize = 4;
const BACKUP: ServerCondition =
    ServerCondition::Answering(StatusCode::MISDIRECTED_REQUEST);
const REAL_ANSWERS: [StatusCode; 5] = [
    StatusCode::OK,
    StatusCode::BAD_REQUEST,
    StatusCode::FORBIDDEN,
    StatusCode::NOT_FOUND,
    StatusCode::INTERNAL_SERVER_ERROR,
];

#[derive(Clone, Copy, Debug)]
enum ServerCondition {
    Silent,
    Answering(StatusCode),
}

#[derive(Debug)]
struct AwaitedAnswer {
    answer: Result<(), NodeError>,
    waited: Duration,
}

fn silent_or_backup() -> impl Strategy<Value = Vec<ServerCondition>> {
    let condition = prop_oneof![Just(ServerCondition::Silent), Just(BACKUP)];
    prop::collection::vec(condition, 0..=MOST_SILENT_OR_BACKUP)
}

fn request_starts() -> impl Strategy<Value = Vec<Duration>> {
    let start =
        (0..LATEST_REQUEST_MILLISECONDS).prop_map(Duration::from_millis);
    prop::collection::vec(start, 1..=MOST_REQUESTS)
}

async fn start_server(
    condition: ServerCondition,
) -> Result<ServerAddress, NodeError> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
    let address = format!("http://{}", listener.local_addr()?);
    if let ServerCondition::Answering(answer) = condition {
        let router = Router::new().fallback(move || async move { answer });
        tokio::spawn(async move { axum::serve(listener, router).await });
    }
    ServerAddress::parse(&address)
}

fn ask_in_order(
    conditions: &[ServerCondition],
) -> Result<Result<(), NodeError>, TestCaseError> {
    build_runtime()?.block_on(async {
        let mut addresses = Vec::new();
        for condition in conditions {
            addresses.push(start_server(*condition).await.map_err(fail)?);
        }
        let dialer = Arc::new(PeerDialer::default());
        let client =
            ServerClient::connect_in_order(&addresses[0], &addresses, &dialer)
                .map_err(fail)?;
        Ok(client.check_health().await)
    })
}

async fn ask_after(start: Duration, client: ServerClient) -> AwaitedAnswer {
    sleep(start).await;
    let asked_at = Instant::now();

    let answer = client.check_health().await;

    let waited = asked_at.elapsed();
    AwaitedAnswer { answer, waited }
}

async fn ask_over_a_silent_link(
    client_secret: &EndpointSecret,
    server_secret: &EndpointSecret,
    starts: Vec<Duration>,
) -> Result<Vec<AwaitedAnswer>, NodeError> {
    let link_point = Arc::new(open_point(client_secret)?);
    let closed_door = open_own_door()?;
    let server_keys = EndpointKeys::from_secret(server_secret);
    let server = server_keys.address_at(closed_door.own_places());
    drop(closed_door);
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&link_point);
    let address = ServerAddress::Peer(server);
    let client = ServerClient::connect(&address, &dialer)?;

    let mut asking = JoinSet::new();
    for start in starts {
        asking.spawn(ask_after(start, client.clone()));
    }
    Ok(asking.join_all().await)
}

async fn ask_while_an_earlier_call_fails(
    client_secret: &EndpointSecret,
    server_secret: &EndpointSecret,
    asked_after: Duration,
    returned_after: Duration,
) -> Result<[AwaitedAnswer; 2], NodeError> {
    let link_point = Arc::new(open_point(client_secret)?);
    let front_door = open_own_door()?;
    let server_keys = EndpointKeys::from_secret(server_secret);
    let server = server_keys.address_at(front_door.own_places());
    let dialer = Arc::new(PeerDialer::default());
    dialer.call_from(&link_point);
    let address = ServerAddress::Peer(server);
    let client = ServerClient::connect(&address, &dialer)?;

    let returning = async {
        sleep(returned_after).await;
        let protocols = vec![APP_SERVER_PROTOCOL_NAME.to_vec()];
        let endpoint =
            ServiceEndpoint::open(&front_door, server_secret, protocols)?;
        endpoint.know_only(&[link_point.address()])?;
        let router = Router::new().fallback(async || StatusCode::OK);
        tokio::spawn(answer_calls(endpoint, router));
        Ok::<_, NodeError>(())
    };
    let (earlier, later, returned) = tokio::join!(
        ask_after(Duration::ZERO, client.clone()),
        ask_after(asked_after, client.clone()),
        returning,
    );
    returned?;
    Ok([earlier, later])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ANSWER_CASES))]

    #[test]
    fn test_deliver_property_a_silent_server_outranks_every_backup(
        asked_before in silent_or_backup(),
        asked_after in silent_or_backup(),
    ) {
        let silent = vec![ServerCondition::Silent];
        let conditions = [asked_before, silent, asked_after].concat();

        let answer = ask_in_order(&conditions)?;

        let is_unreachable =
            matches!(answer, Err(NodeError::ServerUnreachable(_)));
        prop_assert!(is_unreachable, "{:?}", answer);
    }

    #[test]
    fn test_deliver_property_a_real_answer_outranks_the_silent(
        asked_before in silent_or_backup(),
        real_answer in prop::sample::select(REAL_ANSWERS.to_vec()),
        asked_after in silent_or_backup(),
    ) {
        let answering = vec![ServerCondition::Answering(real_answer)];
        let conditions = [asked_before, answering, asked_after].concat();

        let answer = ask_in_order(&conditions)?;

        let answered_status = match answer {
            Ok(()) => StatusCode::OK.as_u16(),
            Err(NodeError::ServerRejected { status, .. }) => status,
            Err(problem) => return Err(fail(problem)),
        };
        prop_assert_eq!(answered_status, real_answer.as_u16());
    }

    #[test]
    fn test_deliver_property_backups_alone_say_what_they_are(
        backup_count in 1..=MOST_SILENT_OR_BACKUP,
    ) {
        let answer = ask_in_order(&vec![BACKUP; backup_count])?;

        let is_backup_refusal = matches!(
            answer,
            Err(NodeError::ServerRejected { status, .. })
                if status == StatusCode::MISDIRECTED_REQUEST.as_u16()
        );
        prop_assert!(is_backup_refusal, "{:?}", answer);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SILENT_LINK_CASES))]

    #[test]
    fn test_dial_wherever_it_is_property_a_silent_link_is_told_in_seconds(
        client_secret in any_secret(),
        server_secret in any_secret(),
        starts in request_starts(),
    ) {
        let runtime = build_paused_runtime()?;

        let asking =
            ask_over_a_silent_link(&client_secret, &server_secret, starts);
        let answers = runtime.block_on(asking).map_err(fail)?;

        for AwaitedAnswer { answer, waited } in &answers {
            let is_unreachable =
                matches!(answer, Err(NodeError::ServerUnreachable(_)));
            prop_assert!(is_unreachable, "{:?}", answer);
            let is_told_in_time = *waited <= LONGEST_WAIT_FOR_A_SILENT_LINK;
            prop_assert!(is_told_in_time, "{:?}", waited);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RETURNING_CASES))]

    #[test]
    fn test_reuse_or_connect_property_no_older_call_fails_a_new_request(
        client_secret in any_secret(),
        server_secret in any_secret(),
        asked_after in ASKED_MILLISECONDS.prop_map(Duration::from_millis),
        returned_after in RETURNED_MILLISECONDS
            .prop_map(Duration::from_millis),
    ) {
        let asking = ask_while_an_earlier_call_fails(
            &client_secret,
            &server_secret,
            asked_after,
            returned_after,
        );
        let [earlier, later] = build_runtime()?
            .block_on(asking)
            .map_err(fail)?;

        prop_assert!(earlier.answer.is_err(), "{:?}", earlier);
        prop_assert!(later.answer.is_ok(), "{:?}", later);
    }
}
