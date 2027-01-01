use std::future::pending;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use agon_modules::devices::{NodeError, ServerClient};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{AttachedFileId, WorkspaceId};
use agon_shared::wire::TIMESTAMP_HEADER;
use axum::Router;
use axum::body::{HttpBody, to_bytes};
use axum::extract::{Request, State};
use axum::http::StatusCode;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use uuid::Uuid;

use crate::device::link_properties::link_runtime::build_runtime;
use crate::device::link_properties::own_servers::call_own_servers;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const UPLOAD_CASES: u32 = 4;
const WAITING_CASES: u32 = 2;
const SMALL_BODY: usize = 64 * 1024;
const LONGEST_UPLOAD: usize = 600 * 1024;
const HANDLING_TIME: Duration = Duration::from_millis(20);
const HOLDING_TIME: Duration = Duration::from_millis(3_000);
const LONGEST_AGE: TimeDelta = TimeDelta::milliseconds(2_700);
const SETTLING_TIME: Duration = Duration::from_millis(300);
const PATIENCE: Duration = Duration::from_secs(3);

#[derive(Debug, Default)]
struct UploadDesk {
    open_count: AtomicUsize,
    most_open: AtomicUsize,
}

fn is_large(request: &Request) -> bool {
    let announced_length = request.body().size_hint().exact();
    announced_length.is_some_and(|length| length > SMALL_BODY as u64)
}

async fn take_in(
    State(desk): State<Arc<UploadDesk>>,
    request: Request,
) -> StatusCode {
    if !is_large(&request) {
        return StatusCode::OK;
    }
    let open_count = desk.open_count.fetch_add(1, Ordering::SeqCst) + 1;
    desk.most_open.fetch_max(open_count, Ordering::SeqCst);
    let is_whole = to_bytes(request.into_body(), LONGEST_UPLOAD).await.is_ok();
    sleep(HANDLING_TIME).await;
    desk.open_count.fetch_sub(1, Ordering::SeqCst);
    if is_whole {
        StatusCode::OK
    } else {
        StatusCode::BAD_REQUEST
    }
}

async fn hold_and_note_age(
    State(ages): State<Arc<Mutex<Vec<TimeDelta>>>>,
    request: Request,
) -> StatusCode {
    let signed_at = request
        .headers()
        .get(TIMESTAMP_HEADER)
        .and_then(|signed_at| signed_at.to_str().ok())
        .and_then(|text| DateTime::parse_from_rfc3339(text).ok());
    let Some(signed_at) = signed_at else {
        return StatusCode::BAD_REQUEST;
    };
    ages.lock().await.push(Utc::now() - signed_at.to_utc());
    let is_whole = to_bytes(request.into_body(), LONGEST_UPLOAD).await.is_ok();
    sleep(HOLDING_TIME).await;
    if is_whole {
        StatusCode::OK
    } else {
        StatusCode::BAD_REQUEST
    }
}

async fn leave_uploads_unread(request: Request) -> StatusCode {
    if is_large(&request) {
        pending::<()>().await;
    }
    StatusCode::OK
}

fn begin_uploads(
    client: &ServerClient,
    lengths: &[usize],
) -> Result<JoinSet<Result<(), NodeError>>, NodeError> {
    let identity = Arc::new(DeviceIdentity::generate()?);
    let mut uploads = JoinSet::new();
    for length in lengths {
        let client = client.clone();
        let identity = Arc::clone(&identity);
        let contents = vec![7; *length];
        uploads.spawn(async move {
            let workspace_id = WorkspaceId(Uuid::new_v4());
            let file_id = AttachedFileId(Uuid::new_v4());
            client
                .signed(&identity)
                .save_attached_file(workspace_id, file_id, contents)
                .await
        });
    }
    Ok(uploads)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UPLOAD_CASES))]

    #[test]
    fn test_deliver_property_large_uploads_go_one_after_another(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        lengths in prop::collection::vec(
            SMALL_BODY + 1..LONGEST_UPLOAD,
            2..8,
        ),
    ) {
        prop_assume!(client_secret != server_secret);
        let desk = Arc::new(UploadDesk::default());
        let router = Router::new()
            .fallback(take_in)
            .with_state(Arc::clone(&desk));

        let outcomes = build_runtime()?.block_on(async {
            let servers = vec![(server_secret, router)];
            let client = call_own_servers(&client_secret, servers)?;
            Ok::<_, NodeError>(
                begin_uploads(&client, &lengths)?.join_all().await,
            )
        }).map_err(fail)?;

        prop_assert!(outcomes.iter().all(Result::is_ok), "{outcomes:?}");
        prop_assert_eq!(outcomes.len(), lengths.len());
        prop_assert_eq!(desk.most_open.load(Ordering::SeqCst), 1);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WAITING_CASES))]

    #[test]
    fn test_deliver_property_a_waiting_upload_is_signed_when_it_leaves(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        lengths in prop::collection::vec(
            SMALL_BODY + 1..LONGEST_UPLOAD,
            2..4,
        ),
    ) {
        prop_assume!(client_secret != server_secret);
        let ages = Arc::new(Mutex::new(Vec::new()));
        let router = Router::new()
            .fallback(hold_and_note_age)
            .with_state(Arc::clone(&ages));

        let (outcomes, ages) = build_runtime()?.block_on(async {
            let servers = vec![(server_secret, router)];
            let client = call_own_servers(&client_secret, servers)?;
            let uploads = begin_uploads(&client, &lengths)?;
            let outcomes = uploads.join_all().await;
            Ok::<_, NodeError>((outcomes, ages.lock().await.clone()))
        }).map_err(fail)?;

        prop_assert!(outcomes.iter().all(Result::is_ok), "{outcomes:?}");
        prop_assert_eq!(ages.len(), lengths.len());
        for age in ages {
            prop_assert!(age < LONGEST_AGE, "{} is signed too early", age);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UPLOAD_CASES))]

    #[test]
    fn test_deliver_property_stuck_uploads_hold_up_no_small_request(
        [client_secret, server_secret] in [any_secret(), any_secret()],
        lengths in prop::collection::vec(
            SMALL_BODY + 1..LONGEST_UPLOAD,
            1..8,
        ),
        small_request_count in 1_usize..5,
    ) {
        prop_assume!(client_secret != server_secret);
        let router = Router::new().fallback(leave_uploads_unread);

        let is_answered = build_runtime()?.block_on(async {
            let servers = vec![(server_secret, router)];
            let client = call_own_servers(&client_secret, servers)?;
            let _uploads = begin_uploads(&client, &lengths)?;
            sleep(SETTLING_TIME).await;
            for _ in 0..small_request_count {
                let asking = timeout(PATIENCE, client.check_health()).await;
                if !matches!(asking, Ok(Ok(()))) {
                    return Ok::<_, NodeError>(false);
                }
            }
            Ok(true)
        }).map_err(fail)?;

        prop_assert!(is_answered);
    }
}
