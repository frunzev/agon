use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use agon_modules::devices::{DeviceRole, SERVER_GROUP_FILES, StoredFile};
use agon_modules::tasks::AttachedFileStorage;
use agon_shared::answering::ServerError;
use agon_shared::ids::{AttachedFileId, WorkspaceId};
use axum::http::{Method, StatusCode};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use tempfile::TempDir;
use uuid::Uuid;

use crate::support::server_properties::attached_file_properties::{
    attached_file_path, older_file_id,
};
use crate::support::server_properties::fixtures::{
    identity_from_seed, pair_device,
};
use crate::support::server_properties::server_group_fixtures::start_group;
use crate::support::server_properties::test_client::block_on;

const ROUTE_CASES: u32 = 4;
const STORAGE_CASES: u32 = 32;
const OUTSIDER_SEED: u8 = 97;
const OUTSIDER_NAME: &str = "phone";
const FILES_FOLDER: &str = "attached-files";
const UNFINISHED_EXTENSION: &str = "tmp";

type FileContents = BTreeMap<u128, Vec<u8>>;

fn any_files() -> impl Strategy<Value = FileContents> {
    btree_map(any::<u128>(), vec(any::<u8>(), 0..300), 1..6)
}

fn stored_path(workspace_id: WorkspaceId, file_number: u128) -> String {
    let file_id = older_file_id(file_number);
    format!("{SERVER_GROUP_FILES}/{}/{file_id}", workspace_id.0)
}

fn describe_files(
    workspace_id: WorkspaceId,
    files: &FileContents,
) -> BTreeSet<StoredFile> {
    let mut described = BTreeSet::new();
    for (file_number, contents) in files {
        described.insert(StoredFile {
            workspace_id,
            file_id: AttachedFileId(older_file_id(*file_number)),
            size: contents.len() as u64,
        });
    }
    described
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ROUTE_CASES))]

    #[test]
    fn test_list_stored_files_property_a_member_gets_every_file(
        files in any_files(),
    ) {
        let fixture = block_on(start_group());
        let workspace_id = fixture.account.workspace_id;
        let (listed, answers) = block_on(async {
            for (file_number, contents) in &files {
                let path = attached_file_path(workspace_id, *file_number);
                let owner = &fixture.account.owner;
                let contents = contents.clone();
                fixture
                    .active
                    .send_signed(owner, Method::PUT, &path, contents)
                    .await;
            }
            let member = &fixture.backup_device;
            let listed =
                fixture.active.get(member, SERVER_GROUP_FILES).await;
            let mut answers = Vec::new();
            for file_number in files.keys() {
                let path = stored_path(workspace_id, *file_number);
                answers.push(fixture.active.get(member, &path).await);
            }
            (listed, answers)
        });

        prop_assert_eq!(listed.status, StatusCode::OK);
        let listed_files: BTreeSet<StoredFile> = listed.json();
        prop_assert_eq!(listed_files, describe_files(workspace_id, &files));
        for (answer, contents) in answers.iter().zip(files.values()) {
            prop_assert_eq!(answer.status, StatusCode::OK);
            prop_assert_eq!(&answer.body, contents);
        }
    }

    #[test]
    fn test_show_stored_file_property_a_member_is_never_forbidden(
        workspace_number in any::<u128>(),
        file_number in any::<u128>(),
    ) {
        let fixture = block_on(start_group());
        let workspace_id = WorkspaceId(Uuid::from_u128(workspace_number));
        let path = stored_path(workspace_id, file_number);

        let answer =
            block_on(fixture.active.get(&fixture.backup_device, &path));

        prop_assert_eq!(answer.status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_list_stored_files_property_other_devices_are_refused(
        is_runner in any::<bool>(),
        file_number in any::<u128>(),
    ) {
        let fixture = block_on(start_group());
        let role = if is_runner {
            DeviceRole::Runner
        } else {
            DeviceRole::Client
        };
        let outsider = identity_from_seed(OUTSIDER_SEED);
        let path = stored_path(fixture.account.workspace_id, file_number);
        let (listed, shown) = block_on(async {
            pair_device(
                &fixture.active,
                &fixture.account,
                &outsider,
                OUTSIDER_NAME,
                role,
            )
            .await;
            let listed =
                fixture.active.get(&outsider, SERVER_GROUP_FILES).await;
            (listed, fixture.active.get(&outsider, &path).await)
        });

        prop_assert_eq!(listed.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(shown.status, StatusCode::FORBIDDEN);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STORAGE_CASES))]

    #[test]
    fn test_list_property_only_finished_files_are_listed(
        files in any_files(),
        workspace_number in any::<u128>(),
        strange_name in "[a-z]{1,8}[.][a-z]{1,4}",
    ) {
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        let workspace_id = WorkspaceId(Uuid::from_u128(workspace_number));
        for (file_number, contents) in &files {
            let file_id = AttachedFileId(older_file_id(*file_number));
            storage.save(workspace_id, file_id, contents)?;
        }
        let files_folder = directory.path().join(FILES_FOLDER);
        fs::write(files_folder.join(&strange_name), [])?;
        let workspace_folder = files_folder.join(workspace_id.0.to_string());
        fs::write(workspace_folder.join(&strange_name), [])?;

        let listed = storage.list()?;

        prop_assert_eq!(listed, describe_files(workspace_id, &files));
        let entry_count = fs::read_dir(workspace_folder)?.count();
        prop_assert_eq!(entry_count, files.len() + 1);
    }

    #[test]
    fn test_save_property_a_failed_save_keeps_the_earlier_file(
        earlier in vec(any::<u8>(), 0..300),
        later in vec(any::<u8>(), 0..300),
        workspace_number in any::<u128>(),
        file_number in any::<u128>(),
    ) {
        let directory = TempDir::new()?;
        let storage = AttachedFileStorage::new(directory.path());
        let workspace_id = WorkspaceId(Uuid::from_u128(workspace_number));
        let file_id = AttachedFileId(Uuid::from_u128(file_number));
        storage.save(workspace_id, file_id, &earlier)?;
        let unfinished = directory
            .path()
            .join(FILES_FOLDER)
            .join(workspace_id.0.to_string())
            .join(file_id.0.to_string())
            .with_extension(UNFINISHED_EXTENSION);
        fs::create_dir(unfinished)?;

        let saving = storage.save(workspace_id, file_id, &later);

        prop_assert!(matches!(saving, Err(ServerError::Storage(_))));
        prop_assert_eq!(storage.read(workspace_id, file_id)?, earlier);
    }
}
