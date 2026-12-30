use agon_modules::devices::DeviceRole;
use axum::http::StatusCode;
use proptest::prelude::*;
use serde_json::Value;

use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::device_place_fixtures::remove_from_workspace;
use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const FORMAT_CASES: u32 = 6;
const RUNNER_SEED: u8 = 41;
const EARLIER_FIELDS: [&str; 4] = [
    "workspaces",
    "workspace_keys",
    "workspaces_needing_new_key",
    "unread_new_keys",
];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FORMAT_CASES))]

    #[test]
    fn test_saved_state_property_workspaces_stay_where_they_always_were(
        name in "[a-z][a-z0-9-]{0,10}",
        loses_a_device in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (home_id, workspace_id, runner_id) = block_on(async {
            let account = create_account(&test).await;
            let runner = identity_from_seed(RUNNER_SEED);
            pair_device(&test, &account, &runner, "runner", DeviceRole::Runner)
                .await;
            let workspace_id = create_workspace(&test, &account, &name).await;
            let runner_id = runner.device_id();
            if loses_a_device {
                let home_id = account.workspace_id;
                let removed =
                    remove_from_workspace(&test, &account, home_id, &runner_id)
                        .await;
                assert_eq!(removed, StatusCode::NO_CONTENT);
            }
            (account.workspace_id, workspace_id, runner_id)
        });

        let saved: Value = serde_json::to_value(read_state(&test))?;

        for field in EARLIER_FIELDS {
            prop_assert!(saved.get(field).is_some(), "{} is missing", field);
        }
        prop_assert!(saved.get("workspace_book").is_none());
        let stored = &saved["workspaces"][workspace_id.0.to_string()];
        prop_assert_eq!(&stored["name"], &Value::from(name));
        let runner_keys = saved["workspace_keys"][&runner_id.0].as_array();
        let runner_key_count = runner_keys.map_or(0, Vec::len);
        prop_assert_eq!(runner_key_count, usize::from(!loses_a_device));
        let waiting = saved["workspaces_needing_new_key"].as_array();
        let expected = if loses_a_device {
            vec![Value::from(home_id.0.to_string())]
        } else {
            Vec::new()
        };
        prop_assert_eq!(waiting, Some(&expected));
    }
}
