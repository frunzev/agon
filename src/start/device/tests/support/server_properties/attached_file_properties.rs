use agon_modules::devices::{DeviceKind, DeviceRole};
use agon_modules::tasks::{
    derive_attached_file_id, remove_old_attached_files,
};
use agon_shared::answering::ServerError;
use agon_shared::ids::WorkspaceId;
use axum::http::{Method, StatusCode};
use chrono::{TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::{Builder, Uuid};

use crate::support::server_properties::deletion_fixtures::workspace_path;
use crate::support::server_properties::device_role_fixtures::create_account_with_second;
use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, start_claimed_run,
};
use crate::support::server_properties::saved_state::block_attached_files;
use crate::support::server_properties::test_client::{TestServer, block_on};

const SECOND_SEED: u8 = 73;
const KEPT_DAYS: i64 = 30;

pub fn older_file_id(file_number: u128) -> Uuid {
    Builder::from_random_bytes(file_number.to_be_bytes()).into_uuid()
}

pub fn attached_file_path(
    workspace_id: WorkspaceId,
    file_number: u128,
) -> String {
    let file_id = older_file_id(file_number);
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
            let path = attached_file_path(account.workspace_id, file_number);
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
    fn test_save_attached_file_property_a_working_runner_replaces_no_file(
        contents in vec(any::<u8>(), 0..300),
        other_contents in vec(any::<u8>(), 301..400),
        file_number in any::<u128>(),
    ) {
        let test = TestServer::start();
        let (statuses, shown) = block_on(async {
            let ClaimedRun { account, holder, other, .. } =
                start_claimed_run(&test).await;
            let path = attached_file_path(account.workspace_id, file_number);
            let mut statuses = Vec::new();
            for (sender, sent_contents) in [
                (&other, &contents),
                (&holder, &contents),
                (&holder, &contents),
                (&holder, &other_contents),
                (&account.owner, &other_contents),
            ] {
                let body = sent_contents.clone();
                let saved =
                    test.send_signed(sender, Method::PUT, &path, body).await;
                statuses.push(saved.status);
            }
            (statuses, test.get(&account.owner, &path).await)
        });

        let expected = [
            StatusCode::FORBIDDEN,
            StatusCode::NO_CONTENT,
            StatusCode::NO_CONTENT,
            StatusCode::CONFLICT,
            StatusCode::CONFLICT,
        ];
        prop_assert_eq!(statuses, expected);
        prop_assert_eq!(shown.body, contents);
    }

    #[test]
    fn test_save_attached_file_property_an_id_of_other_contents_is_refused(
        contents in vec(any::<u8>(), 0..300),
        other_contents in vec(any::<u8>(), 0..300),
    ) {
        prop_assume!(contents != other_contents);
        let test = TestServer::start();
        let file_id = derive_attached_file_id(&contents).0;
        let (refused, saved) = block_on(async {
            let account = create_account(&test).await;
            let owner = &account.owner;
            let folder = workspace_path(account.workspace_id);
            let path = format!("{folder}/attached-files/{file_id}");
            let refused = test
                .send_signed(owner, Method::PUT, &path, other_contents)
                .await;
            let saved =
                test.send_signed(owner, Method::PUT, &path, contents).await;
            (refused, saved)
        });

        prop_assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(saved.status, StatusCode::NO_CONTENT);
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
            let path = attached_file_path(account.workspace_id, file_number);
            let unknown_file = test.get(owner, &path).await;
            let stranger = WorkspaceId(Uuid::from_u128(workspace_number));
            let path = attached_file_path(stranger, file_number);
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
            let path = attached_file_path(account.workspace_id, file_number);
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
            let path = attached_file_path(account.workspace_id, file_number);
            test.send_signed(&account.owner, Method::PUT, &path, contents)
                .await
        });

        let removal = remove_old_attached_files(&test.server);

        prop_assert_eq!(saved.status, StatusCode::INTERNAL_SERVER_ERROR);
        prop_assert!(matches!(removal, Err(ServerError::Storage(_))));
    }
}
