use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_builders::{PreparedWorkspace, prepare_workspace};
use crate::support::command_handler_properties::handler_desk::{
    HANDLER_CASES, count_requests_to, list_views, name_strategy, read_problem,
};
use crate::support::property_failure::fail;

const PUT_METHOD: &str = "PUT";
const WORKSPACES_PATH: &str = "/workspaces/";
const INVALID_NAME_PATTERN: &str = "[a-z]{0,6}[A-Z _/.]{1,3}";
const NAME_PROBLEM_START: &str = "a name can only use";
const MOST_RENAMES: usize = 3;

fn rename(prepared: &PreparedWorkspace, name: &str) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "rename_workspace",
        "workspace_id": prepared.workspace_id,
        "name": name,
    }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDLER_CASES))]

    #[test]
    fn test_handle_device_command_property_the_newest_name_is_listed(
        names in prop::collection::vec(name_strategy(), 1..=MOST_RENAMES),
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let mut expected = list_views(&prepared.device, "list_workspaces")
            .map_err(fail)?;

        for name in &names {
            let renamed = rename(&prepared, name).map_err(fail)?;

            expected[0]["workspace"]["name"] = json!(name);
            prop_assert_eq!(&renamed, &expected[0]["workspace"]);
        }

        let listed = list_views(&prepared.device, "list_workspaces")
            .map_err(fail)?;
        prop_assert_eq!(listed, expected);
    }

    #[test]
    fn test_handle_device_command_property_an_invalid_name_is_never_sent(
        name in INVALID_NAME_PATTERN,
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let server = &prepared.server;
        let sent_before =
            count_requests_to(server, PUT_METHOD, WORKSPACES_PATH);

        let problem = read_problem(rename(&prepared, &name));

        prop_assert!(problem.starts_with(NAME_PROBLEM_START), "{}", problem);
        let sent_after =
            count_requests_to(server, PUT_METHOD, WORKSPACES_PATH);
        prop_assert_eq!(sent_after, sent_before);
    }
}
