use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::json;
use uuid::Uuid;

use crate::support::command_builders::prepare_workspace;

const FOREIGN_CASES: u32 = 4;
const LISTING_COMMANDS: [&str; 7] = [
    "list_tasks",
    "list_jobs",
    "list_projects",
    "list_workflows",
    "list_skills",
    "list_rules",
    "list_runners",
];

#[test]
fn test_key_for_property_no_listing_opens_a_foreign_workspace() {
    let prepared = match prepare_workspace() {
        Ok(prepared) => prepared,
        Err(message) => panic!("the workspace is prepared: {message}"),
    };
    let mut runner = TestRunner::new(Config::with_cases(FOREIGN_CASES));

    let outcome = runner.run(&any::<u128>(), |bits| {
        let foreign_id = Uuid::from_u128(bits);
        for name in LISTING_COMMANDS {
            let own = prepared.device.run(&json!({
                "command": name,
                "workspace_id": prepared.workspace_id,
            }));
            let foreign = prepared.device.run(&json!({
                "command": name,
                "workspace_id": foreign_id,
            }));

            prop_assert!(own.is_ok(), "{name}: {own:?}");
            prop_assert_eq!(
                foreign,
                Err(format!(
                    "this device holds no key for workspace {foreign_id}"
                ))
            );
        }
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
