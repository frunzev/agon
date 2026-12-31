use agon_modules::projects::SetProtectedFilesRequest;
use agon_modules::workspaces::Workspace;
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::ProtectedFiles;
use axum::http::StatusCode;
use proptest::collection::btree_set;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    claim_workspace_task, create_account_with_runner,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, read_workspace,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const PROTECTED_FILES_CASES: u32 = 6;
const RUNNER_SLOTS: u32 = 2;
const STRANGER_SEED: u8 = 93;

fn protected_files() -> impl Strategy<Value = ProtectedFiles> {
    btree_set("~/\\.[a-z]{1,8}|[a-z]{1,8}\\.pem", 0..6).prop_map(|names| {
        ProtectedFiles {
            patterns: names.into_iter().collect(),
        }
    })
}

fn protected_files_path(workspace_id: WorkspaceId) -> String {
    format!("/workspaces/{}/protected-files", workspace_id.0)
}

async fn set_protected_files(
    test: &TestServer,
    account: &Account,
    protected_files: ProtectedFiles,
) -> Workspace {
    let request = SetProtectedFilesRequest {
        protected_files,
        proof: None,
    };
    let path = protected_files_path(account.workspace_id);
    let response = test.put(&account.owner, &path, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

#[test]
fn test_create_account_starts_the_workspace_with_the_default_list() {
    let test = TestServer::start();

    let workspace = block_on(async {
        let account = create_account(&test).await;
        read_workspace(&test, &account).await
    });

    assert_eq!(workspace.protected_files, ProtectedFiles::default());
}

#[test]
fn test_set_protected_files_refuses_outsiders() {
    let test = TestServer::start();
    let stranger = identity_from_seed(STRANGER_SEED);

    let status = block_on(async {
        let account = create_account(&test).await;
        let request = SetProtectedFilesRequest {
            protected_files: ProtectedFiles {
                patterns: Vec::new(),
            },
            proof: None,
        };
        let path = protected_files_path(account.workspace_id);
        test.put(&stranger, &path, &request).await.status
    });

    assert!(status.is_client_error(), "{status}");
}

#[test]
fn test_set_protected_files_refuses_an_invalid_pattern() {
    let test = TestServer::start();

    let (status, listed) = block_on(async {
        let account = create_account(&test).await;
        let request = SetProtectedFilesRequest {
            protected_files: ProtectedFiles {
                patterns: vec!["~/../secret".to_owned()],
            },
            proof: None,
        };
        let path = protected_files_path(account.workspace_id);
        let status = test.put(&account.owner, &path, &request).await.status;
        (status, read_workspace(&test, &account).await)
    });

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(listed.protected_files, ProtectedFiles::default());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROTECTED_FILES_CASES))]

    #[test]
    fn test_set_protected_files_property_the_list_is_kept(
        protected in protected_files(),
    ) {
        let test = TestServer::start();

        let (answered, listed) = block_on(async {
            let account = create_account(&test).await;
            let answered =
                set_protected_files(&test, &account, protected.clone()).await;
            let listed = read_workspace(&test, &account).await;
            (answered, listed)
        });

        prop_assert_eq!(&answered.protected_files, &protected);
        prop_assert_eq!(&listed.protected_files, &protected);
    }

    #[test]
    fn test_claim_next_run_property_carries_the_protected_files(
        protected in protected_files(),
    ) {
        let test = TestServer::start();

        let assignment = block_on(async {
            let (account, runner) =
                create_account_with_runner(&test, RUNNER_SLOTS).await;
            set_protected_files(&test, &account, protected.clone()).await;
            claim_workspace_task(&test, &account, &runner).await
        });

        prop_assert_eq!(assignment.protected_files, protected);
    }
}
