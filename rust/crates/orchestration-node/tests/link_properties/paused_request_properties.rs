use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use orchestration_node::node_error::NodeError;
use orchestration_node::server_client::ServerClient;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;
use tokio::time::timeout;
use uuid::Uuid;

use crate::link_properties::link_runtime::build_runtime;
use crate::link_properties::own_servers::call_own_servers;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const PAUSED_CASES: u32 = 8;
const MOST_PAUSED: usize = 6;
const LONGEST_START_MILLISECONDS: u64 = 40;
const LARGE_BODY: usize = 300 * 1024;
const PATIENCE: Duration = Duration::from_secs(10);

type Asking<'client> =
    Pin<Box<dyn Future<Output = Result<(), NodeError>> + 'client>>;

#[derive(Clone, Copy, Debug)]
struct PausedRequest {
    is_upload: bool,
    paused_after: Duration,
}

fn paused_requests() -> impl Strategy<Value = Vec<PausedRequest>> {
    let request = (any::<bool>(), 0..LONGEST_START_MILLISECONDS).prop_map(
        |(is_upload, milliseconds)| PausedRequest {
            is_upload,
            paused_after: Duration::from_millis(milliseconds),
        },
    );
    prop::collection::vec(request, 1..=MOST_PAUSED)
}

async fn answer_at_length(request: Request) -> Vec<u8> {
    let _body = to_bytes(request.into_body(), LARGE_BODY).await;
    vec![7; LARGE_BODY]
}

fn ask<'client>(
    client: &'client ServerClient,
    identity: &'client Arc<DeviceIdentity>,
    is_upload: bool,
) -> Asking<'client> {
    if !is_upload {
        return Box::pin(client.check_health());
    }
    Box::pin(async {
        let workspace_id = WorkspaceId(Uuid::new_v4());
        let file_id = AttachedFileId(Uuid::new_v4());
        let contents = vec![7; LARGE_BODY];
        client
            .signed(identity)
            .save_attached_file(workspace_id, file_id, contents)
            .await
    })
}

async fn ask_beside_paused_requests(
    client_secret: &EndpointSecret,
    server_secret: EndpointSecret,
    is_linked_before: bool,
    requests: &[PausedRequest],
) -> Result<bool, NodeError> {
    let router = Router::new().fallback(answer_at_length);
    let client =
        call_own_servers(client_secret, vec![(server_secret, router)])?;
    let identity = Arc::new(DeviceIdentity::generate()?);
    if is_linked_before {
        client.check_health().await?;
    }

    let mut paused = Vec::new();
    for request in requests {
        let mut asking = ask(&client, &identity, request.is_upload);
        let _answer = timeout(request.paused_after, &mut asking).await;
        paused.push(asking);
    }
    for is_upload in [false, true] {
        let asking = ask(&client, &identity, is_upload);
        if !matches!(timeout(PATIENCE, asking).await, Ok(Ok(()))) {
            return Ok(false);
        }
    }
    drop(paused);
    Ok(true)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PAUSED_CASES))]

    #[test]
    fn test_deliver_property_paused_requests_hold_up_no_other(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        is_linked_before in any::<bool>(),
        requests in paused_requests(),
    ) {
        prop_assume!(client_secret != server_secret);

        let asking = ask_beside_paused_requests(
            &client_secret,
            server_secret,
            is_linked_before,
            &requests,
        );
        let is_answered = build_runtime()?.block_on(asking).map_err(fail)?;

        prop_assert!(is_answered);
    }
}
