use agon_modules::devices::{AuditView, DeviceRole};
use agon_modules::workspaces::AddWorkspaceDeviceRequest;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, workspace_path,
};
use crate::support::server_properties::device_role_fixtures::device_role;
use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device, sealed_key_for,
};
use crate::support::server_properties::helper_device::pair_helper;
use crate::support::server_properties::test_client::{TestServer, block_on};

const READER_CASES: u32 = 8;
const READER_SEED: u8 = 42;
const READER_NAME: &str = "reader";
const AUDIT_PATH: &str = "/audit";
const NAME_PATTERN: &str = "[a-z]{8,20}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(READER_CASES))]

    #[test]
    fn test_show_audit_log_property_only_a_client_in_every_workspace_reads(
        role in device_role(),
        is_in_other in any::<bool>(),
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (read, owned) = block_on(async {
            let account = create_account(&test).await;
            let reader = identity_from_seed(READER_SEED);
            pair_device(&test, &account, &reader, READER_NAME, role).await;
            let other_id = create_workspace(&test, &account, &name).await;
            if is_in_other {
                let path = format!("{}/devices", workspace_path(other_id));
                let request = AddWorkspaceDeviceRequest {
                    device_id: reader.device_id(),
                    sealed_workspace_key: sealed_key_for(other_id),
                };
                test.post(&account.owner, &path, &request).await;
            }
            let read = test.get(&reader, AUDIT_PATH).await;
            let owned: AuditView =
                test.get(&account.owner, AUDIT_PATH).await.json();
            (read, owned)
        });

        let is_allowed = is_in_other && role != DeviceRole::Runner;
        if is_allowed {
            prop_assert_eq!(read.status, StatusCode::OK);
            let shown: AuditView = read.json();
            prop_assert_eq!(shown.entries.len(), owned.entries.len());
        } else {
            prop_assert_eq!(read.status, StatusCode::FORBIDDEN);
        }
    }

    #[test]
    fn test_show_audit_log_property_a_foreign_workspace_is_never_named(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (before, after) = block_on(async {
            let account = create_account(&test).await;
            let helper = pair_helper(&test, &account).await;
            let before = test.get(&helper.owner, AUDIT_PATH).await;
            create_workspace(&test, &account, &name).await;
            (before, test.get(&helper.owner, AUDIT_PATH).await)
        });

        prop_assert_eq!(before.status, StatusCode::OK);
        let shown_text = String::from_utf8_lossy(&after.body);
        prop_assert!(!shown_text.contains(&name), "{shown_text}");
        prop_assert_eq!(after.status, StatusCode::FORBIDDEN);
    }
}
