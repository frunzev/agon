use axum::http::StatusCode;
use orchestration_api::catalog::RenameWorkspaceRequest;
use orchestration_api::updates::AuditView;
use orchestration_core::device::DeviceRole;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::workspace::Workspace;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;
use uuid::Uuid;

use crate::fixtures::{
    WORKSPACE_NAME, create_account, identity_from_seed, pair_device,
    read_workspace,
};
use crate::test_client::{TestResponse, TestServer, block_on};

const RENAME_CASES: u32 = 6;
const STRANGER_SEED: u8 = 93;
const RUNNER_SEED: u8 = 94;
const RUNNER_NAME: &str = "gpu-box";
const NEW_NAME_PATTERN: &str = "[a-z][a-z0-9-]{4,39}";
const INVALID_NAME_PATTERN: &str = "[a-z]{0,6}[A-Z _/.]{1,3}|[a-z]{41,50}";
const AUDIT_PATH: &str = "/audit";

async fn rename(
    test: &TestServer,
    caller: &DeviceIdentity,
    workspace_id: WorkspaceId,
    name: &str,
) -> TestResponse {
    let request = RenameWorkspaceRequest {
        name: name.to_owned(),
    };
    let path = format!("/workspaces/{}/name", workspace_id.0);
    test.put(caller, &path, &request).await
}

fn rename_own_workspace(name: &str) -> (Workspace, TestResponse, Workspace) {
    let test = TestServer::start();
    block_on(async {
        let account = create_account(&test).await;
        let before = read_workspace(&test, &account).await;
        let answer =
            rename(&test, &account.owner, account.workspace_id, name).await;
        (before, answer, read_workspace(&test, &account).await)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RENAME_CASES))]

    #[test]
    fn test_rename_workspace_property_changes_nothing_but_the_name(
        name in NEW_NAME_PATTERN,
    ) {
        let (before, answer, after) = rename_own_workspace(&name);

        let renamed = Workspace { name, ..before };
        prop_assert_eq!(answer.status, StatusCode::OK);
        prop_assert_eq!(&answer.json::<Workspace>(), &renamed);
        prop_assert_eq!(after, renamed);
    }

    #[test]
    fn test_rename_workspace_property_an_invalid_name_saves_nothing(
        name in INVALID_NAME_PATTERN,
    ) {
        let (before, answer, after) = rename_own_workspace(&name);

        prop_assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_rename_workspace_property_only_a_client_in_it_may_do_it(
        name in NEW_NAME_PATTERN,
        other_workspace_uuid in any::<u128>(),
    ) {
        let test = TestServer::start();
        let stranger = identity_from_seed(STRANGER_SEED);
        let runner = identity_from_seed(RUNNER_SEED);
        let other_id = WorkspaceId(Uuid::from_u128(other_workspace_uuid));

        let (before, refusals, after) = block_on(async {
            let account = create_account(&test).await;
            pair_device(
                &test,
                &account,
                &runner,
                RUNNER_NAME,
                DeviceRole::Runner,
            )
            .await;
            let own_id = account.workspace_id;
            let before = read_workspace(&test, &account).await;
            let refusals = [
                rename(&test, &stranger, own_id, &name).await.status,
                rename(&test, &runner, own_id, &name).await.status,
                rename(&test, &account.owner, other_id, &name).await.status,
            ];
            (before, refusals, read_workspace(&test, &account).await)
        });

        let expected = [
            StatusCode::UNAUTHORIZED,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
        ];
        prop_assert_eq!(refusals, expected);
        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_rename_workspace_property_the_log_holds_both_names(
        name in NEW_NAME_PATTERN,
    ) {
        let test = TestServer::start();

        let audit_log: AuditView = block_on(async {
            let account = create_account(&test).await;
            rename(&test, &account.owner, account.workspace_id, &name).await;
            test.get(&account.owner, AUDIT_PATH).await.json()
        });

        let last_event = audit_log.entries.last().map(|entry| &entry.event);
        let expected = format!("Renamed workspace {WORKSPACE_NAME} to {name}");
        prop_assert_eq!(last_event, Some(&expected));
    }
}
