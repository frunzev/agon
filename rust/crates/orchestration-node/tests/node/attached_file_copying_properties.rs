use std::collections::{BTreeMap, BTreeSet};
use std::future::IntoFuture;
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::get;
use axum::{Json, Router};
use orchestration_api::routes::{SERVER_GROUP_FILE, SERVER_GROUP_FILES};
use orchestration_api::server_group::StoredFile;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use orchestration_node::attached_file_copying::copy_missing_files;
use orchestration_node::node_error::NodeError;
use orchestration_node::server_address::ServerAddress;
use orchestration_node::server_client::{PeerDialer, ServerClient};
use orchestration_security::attached_file_ids::derive_attached_file_id;
use orchestration_security::identity::DeviceIdentity;
use orchestration_server::AttachedFileStorage;
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::net::TcpListener;
use uuid::{Builder, Uuid};

use crate::support::property_failure::fail;
use crate::support::runner_access::test_runtime;

const COPY_CASES: u32 = 16;
const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";
const WORKSPACE_ID: WorkspaceId = WorkspaceId(Uuid::from_u128(7));

type FileContents = BTreeMap<Uuid, Vec<u8>>;

#[derive(Clone, Debug, Default)]
struct ScriptedLeader {
    listing: BTreeSet<StoredFile>,
    contents: FileContents,
}

impl ScriptedLeader {
    fn holding(contents: FileContents) -> Self {
        let mut listing = BTreeSet::new();
        for (file_uuid, sealed_contents) in &contents {
            listing.insert(StoredFile {
                workspace_id: WORKSPACE_ID,
                file_id: AttachedFileId(*file_uuid),
                size: sealed_contents.len() as u64,
            });
        }
        Self { listing, contents }
    }

    fn into_router(self) -> Router {
        Router::new()
            .route(SERVER_GROUP_FILES, get(list_files))
            .route(SERVER_GROUP_FILE, get(show_file))
            .with_state(Arc::new(self))
    }
}

async fn list_files(
    State(leader): State<Arc<ScriptedLeader>>,
) -> Json<BTreeSet<StoredFile>> {
    Json(leader.listing.clone())
}

async fn show_file(
    State(leader): State<Arc<ScriptedLeader>>,
    Path((_workspace_uuid, file_uuid)): Path<(Uuid, Uuid)>,
) -> Result<Vec<u8>, StatusCode> {
    let contents = leader.contents.get(&file_uuid).cloned();
    contents.ok_or(StatusCode::NOT_FOUND)
}

fn copy_from(
    router: Router,
    storage: &AttachedFileStorage,
) -> Result<Result<(), NodeError>, TestCaseError> {
    test_runtime().map_err(fail)?.block_on(async {
        let listener = TcpListener::bind(LOOPBACK_ADDRESS).await?;
        let web_address = format!("http://{}", listener.local_addr()?);
        tokio::spawn(axum::serve(listener, router).into_future());

        let dialer = Arc::new(PeerDialer::default());
        let address = ServerAddress::Web(web_address);
        let leader = ServerClient::connect(&address, &dialer)?;
        let identity = Arc::new(DeviceIdentity::generate()?);
        Ok(copy_missing_files(&leader.signed(&identity), storage).await)
    })
}

fn any_contents() -> impl Strategy<Value = FileContents> {
    btree_map(any_older_id(), vec(any::<u8>(), 0..200), 1..20)
}

fn any_older_id() -> impl Strategy<Value = Uuid> {
    any::<[u8; 16]>()
        .prop_map(|bytes| Builder::from_random_bytes(bytes).into_uuid())
}

fn serve_one_file(file_id: AttachedFileId, held: &[u8]) -> Router {
    let files = FileContents::from([(file_id.0, held.to_vec())]);
    ScriptedLeader::holding(files).into_router()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COPY_CASES))]

    #[test]
    fn test_copy_missing_files_property_every_file_arrives_unchanged(
        contents in any_contents(),
    ) {
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        let leader = ScriptedLeader::holding(contents.clone());
        let listing = leader.listing.clone();

        copy_from(leader.into_router(), &storage)??;

        prop_assert_eq!(storage.list()?, listing);
        for (file_uuid, sealed_contents) in contents {
            let file_id = AttachedFileId(file_uuid);
            let copied = storage.read(WORKSPACE_ID, file_id)?;
            prop_assert_eq!(copied, sealed_contents);
        }
    }

    #[test]
    fn test_copy_missing_files_property_a_broken_file_is_not_kept(
        file_uuid in any_older_id(),
        contents in vec(any::<u8>(), 0..200),
        missing_bytes in 1_u64..100,
    ) {
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        let leader = ScriptedLeader {
            listing: BTreeSet::from([StoredFile {
                workspace_id: WORKSPACE_ID,
                file_id: AttachedFileId(file_uuid),
                size: contents.len() as u64 + missing_bytes,
            }]),
            contents: FileContents::from([(file_uuid, contents)]),
        };

        let copying = copy_from(leader.into_router(), &storage)?;

        let is_refused =
            matches!(copying, Err(NodeError::UnexpectedAnswer(_)));
        prop_assert!(is_refused, "{copying:?}");
        prop_assert!(storage.list()?.is_empty());
    }

    #[test]
    fn test_copy_missing_files_property_a_swapped_file_is_not_kept(
        contents in vec(any::<u8>(), 0..200),
        other_contents in vec(any::<u8>(), 0..200),
    ) {
        prop_assume!(contents != other_contents);
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        let file_id = derive_attached_file_id(&contents);
        let swapping = serve_one_file(file_id, &other_contents);
        let honest = serve_one_file(file_id, &contents);

        let swapped = copy_from(swapping, &storage)?;
        let is_kept = !storage.list()?.is_empty();
        copy_from(honest, &storage)??;

        prop_assert!(swapped.is_err());
        prop_assert!(!is_kept);
        prop_assert_eq!(storage.read(WORKSPACE_ID, file_id)?, contents);
    }

    #[test]
    fn test_copy_missing_files_property_a_removed_file_is_skipped(
        contents in any_contents(),
        removed_uuid in any::<u128>().prop_map(Uuid::from_u128),
    ) {
        prop_assume!(!contents.contains_key(&removed_uuid));
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        let mut leader = ScriptedLeader::holding(contents.clone());
        let kept_files = leader.listing.clone();
        leader.listing.insert(StoredFile {
            workspace_id: WORKSPACE_ID,
            file_id: AttachedFileId(removed_uuid),
            size: 0,
        });

        copy_from(leader.into_router(), &storage)??;

        prop_assert_eq!(storage.list()?, kept_files);
    }

    #[test]
    fn test_copy_missing_files_property_an_older_server_is_no_problem(
        held_contents in any_contents(),
    ) {
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        for (file_uuid, sealed_contents) in held_contents {
            let file_id = AttachedFileId(file_uuid);
            storage.save(WORKSPACE_ID, file_id, &sealed_contents)?;
        }
        let held_files = storage.list()?;

        copy_from(Router::new(), &storage)??;

        prop_assert_eq!(storage.list()?, held_files);
    }
}
