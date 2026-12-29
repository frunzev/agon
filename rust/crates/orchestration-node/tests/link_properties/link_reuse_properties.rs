use std::io;
use std::sync::Arc;
use std::time::Duration;

use orchestration_node::node_error::NodeError;
use orchestration_node::server_client::ServerClient;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::PeerStream;
use orchestration_p2p::service_endpoint::ServiceEndpoint;
use proptest::prelude::*;
use tokio::io::AsyncWriteExt;
use tokio::sync::{Semaphore, watch};
use tokio::task::JoinSet;
use tokio::time::timeout;

use crate::link_properties::link_runtime::build_runtime;
use crate::link_properties::own_servers::{call_in_order, open_own_server};
use crate::link_properties::request_reading::read_whole_request;
use crate::support::link_points::open_point;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const REUSE_CASES: u32 = 6;
const MOST_DELAYED: usize = 5;
const PATIENCE: Duration = Duration::from_secs(10);
const EMPTY_ANSWER: &[u8] = b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n";

type LinkNumbers = watch::Sender<Vec<usize>>;

async fn answer_on_later_links(
    endpoint: ServiceEndpoint,
    link_numbers: Arc<LinkNumbers>,
    failures: Arc<Semaphore>,
) {
    let mut link_number = 0;
    while let Ok(connection) = endpoint.accept().await {
        link_number += 1;
        let link_numbers = Arc::clone(&link_numbers);
        let failures = Arc::clone(&failures);
        tokio::spawn(async move {
            while let Ok(stream) = connection.accept_stream().await {
                tokio::spawn(answer(
                    stream,
                    link_number,
                    Arc::clone(&link_numbers),
                    Arc::clone(&failures),
                ));
            }
        });
    }
}

async fn answer(
    mut stream: PeerStream,
    link_number: usize,
    link_numbers: Arc<LinkNumbers>,
    failures: Arc<Semaphore>,
) -> io::Result<()> {
    read_whole_request(&mut stream).await?;
    link_numbers.send_modify(|numbers| numbers.push(link_number));
    if link_number == 1 {
        let failure = failures.acquire().await.map_err(io::Error::other)?;
        failure.forget();
        return Ok(());
    }
    stream.write_all(EMPTY_ANSWER).await?;
    stream.shutdown().await
}

async fn fail_one_after_another(
    client: &ServerClient,
    delayed_count: usize,
    link_numbers: &LinkNumbers,
    failures: &Semaphore,
) -> Result<(), NodeError> {
    let mut delayed = JoinSet::new();
    for _ in 0..delayed_count {
        let client = client.clone();
        delayed.spawn(async move { client.check_health().await });
    }
    let mut seen_numbers = link_numbers.subscribe();
    let are_all_waiting =
        seen_numbers.wait_for(|numbers| numbers.len() == delayed_count);
    timeout(PATIENCE, are_all_waiting)
        .await
        .map_err(|_| NodeError::LinkTimedOut)?
        .map_err(|_| NodeError::LinkTimedOut)?;

    for _ in 0..delayed_count {
        failures.add_permits(1);
        let _lost_answer = delayed.join_next().await;
        client.check_health().await?;
    }
    Ok(())
}

async fn list_used_links(
    client_secret: &EndpointSecret,
    server_secret: &EndpointSecret,
    delayed_count: usize,
) -> Result<Vec<usize>, NodeError> {
    let link_point = Arc::new(open_point(client_secret)?);
    let (endpoint, address) = open_own_server(&link_point, server_secret)?;
    let client = call_in_order(&link_point, &[address])?;
    let link_numbers = Arc::new(watch::Sender::new(Vec::new()));
    let failures = Arc::new(Semaphore::new(0));
    tokio::spawn(answer_on_later_links(
        endpoint,
        Arc::clone(&link_numbers),
        Arc::clone(&failures),
    ));

    fail_one_after_another(&client, delayed_count, &link_numbers, &failures)
        .await?;
    Ok(link_numbers.borrow().clone())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REUSE_CASES))]

    #[test]
    fn test_deliver_property_a_late_failure_keeps_the_newer_link(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        delayed_count in 1..=MOST_DELAYED,
    ) {
        prop_assume!(client_secret != server_secret);

        let listing =
            list_used_links(&client_secret, &server_secret, delayed_count);
        let used_links = build_runtime()?.block_on(listing).map_err(fail)?;

        let expected =
            [vec![1; delayed_count], vec![2; delayed_count]].concat();
        prop_assert_eq!(used_links, expected);
    }
}
