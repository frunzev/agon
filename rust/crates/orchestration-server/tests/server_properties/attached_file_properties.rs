use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use orchestration_core::device::{DeviceKind, DeviceRole};
use orchestration_core::identifiers::WorkspaceId;
use orchestration_server::{ServerError, remove_old_attached_files};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::device_role_fixtures::create_account_with_second;
use crate::fixtures::{create_account, identity_from_seed};
use crate::saved_state::block_attached_files;
use crate::test_client::{TestServer, block_on};

const SECOND_SEED: u8 = 73;
const KEPT_DAYS: i64 = 30;

fn file_path(workspace_id: WorkspaceId, file_number: u128) -> String {
    let file_id = Uuid::from_u128(file_number);
    format!("/workspaces/{}/attached-files/{file_id}", workspace_id.0)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_save_attached_file_property_a_runner_reads_the_same_bytes(
        contents in vec(any::<u8>(), 0..500),
        file_number in any::<u128>(),
    ) {
        let test = TestServer::start();
        let runner = identity_from_seed(SECOND_SEED);
        let (saved, shown, refused) = block_on(async {
            let role = DeviceRole::Runner;
            let kind = DeviceKind::Computer;
            let account =
                create_account_with_second(&test, &runner, role, kind).await;
            let path = file_path(account.workspace_id, file_number);
            let saved = test
                .send_signed(
                    &account.owner,
                    Method::PUT,
                    &path,
                    contents.clone(),
                )
                .await;
            let shown = test.get(&runner, &path).await;
            let refused = test
                .send_signed(&runner, Method::PUT, &path, Vec::new())
                .await;
            (saved, shown, refused)
        });

        prop_assert_eq!(saved.status, StatusCode::NO_CONTENT);
        prop_assert_eq!(shown.status, StatusCode::OK);
        prop_assert_eq!(shown.body, contents);
        prop_assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }

    #[test]
    fn test_show_attached_file_property_unknown_files_are_not_found(
        file_number in any::<u128>(),
        workspace_number in any::<u128>(),
    ) {
        let test = TestServer::start();
        let (unknown_file, unknown_workspace) = block_on(async {
            let account = create_account(&test).await;
            let owner = &account.owner;
            let path = file_path(account.workspace_id, file_number);
            let unknown_file = test.get(owner, &path).await;
            let stranger = WorkspaceId(Uuid::from_u128(workspace_number));
            let path = file_path(stranger, file_number);
            let unknown_workspace = test.get(owner, &path).await;
            (unknown_file, unknown_workspace)
        });

        prop_assert_eq!(unknown_file.status, StatusCode::NOT_FOUND);
        prop_assert!(unknown_workspace.status.is_client_error());
    }

    #[test]
    fn test_remove_old_attached_files_property_only_old_files_go(
        margin_hours in 1_i64..700,
        file_number in any::<u128>(),
    ) {
        let test = TestServer::start();
        let margin = TimeDelta::hours(margin_hours);
        let (early, late) = block_on(async {
            let account = create_account(&test).await;
            let owner = &account.owner;
            let path = file_path(account.workspace_id, file_number);
            test.send_signed(owner, Method::PUT, &path, Vec::new())
                .await;
            let end = Utc::now() + TimeDelta::days(KEPT_DAYS);

            test.clock.advance(end - margin - test.now());
            let early_removal = remove_old_attached_files(&test.server);
            let early = test.get(owner, &path).await;
            test.clock.advance(margin + margin);
            let late_removal = remove_old_attached_files(&test.server);
            let late = test.get(owner, &path).await;
            assert!(early_removal.is_ok() && late_removal.is_ok());
            (early, late)
        });

        prop_assert_eq!(early.status, StatusCode::OK);
        prop_assert_eq!(late.status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_save_attached_file_property_a_blocked_folder_is_told(
        contents in vec(any::<u8>(), 0..500),
        file_number in any::<u128>(),
    ) {
        let test = TestServer::start();
        block_attached_files(&test);
        let saved = block_on(async {
            let account = create_account(&test).await;
            let path = file_path(account.workspace_id, file_number);
            test.send_signed(&account.owner, Method::PUT, &path, contents)
                .await
        });

        let removal = remove_old_attached_files(&test.server);

        prop_assert_eq!(saved.status, StatusCode::INTERNAL_SERVER_ERROR);
        prop_assert!(matches!(removal, Err(ServerError::Storage(_))));
    }
}
