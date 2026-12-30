use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::answer_changing_server::ChangedRoute;
use crate::support::tampered_answer_properties::tampered_desk::open_tampered_desk_or_panic;

const WORKSPACE_CASES: u32 = 2;
const WORKSPACE_NAME_PATTERN: &str = "[a-z]{3,10}";
const ACCOUNTS_ROUTE: &str = "/accounts";

fn hide_workspaces(account: &mut Value) {
    account["workspaces"] = json!([]);
}

#[test]
fn test_create_workspace_property_a_hidden_workspace_is_not_claimed() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(WORKSPACE_CASES));

    let outcome = runner.run(&WORKSPACE_NAME_PATTERN, |name| {
        desk.server.change_answers(ChangedRoute {
            route_start: ACCOUNTS_ROUTE,
            change: hide_workspaces,
        });
        let created = desk
            .approver
            .run(&json!({ "command": "create_workspace", "name": name }));
        desk.server.answer_honestly();

        let problem = created.err().unwrap_or_default();
        prop_assert!(problem.starts_with("workspace "), "{}", problem);
        prop_assert!(problem.ends_with(" was not found"), "{}", problem);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
