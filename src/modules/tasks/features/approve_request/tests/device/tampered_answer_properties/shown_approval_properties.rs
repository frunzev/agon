use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::answer_changing_server::{AnswerChange, ChangedRoute};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::shown_approvals::describe_shown_decision;
use crate::support::tampered_answer_properties::tampered_desk::TamperedDesk;
use crate::support::test_device::TestDevice;

const APPROVAL_CASES: u32 = 3;
const APPROVALS_ROUTE: &str = "/approvals";
const TARGET_PATTERN: &str = "[a-z][a-z0-9-]{0,12}";
const DECISION_NAMES: [&str; 2] = ["approved", "denied"];
const FORGED_RUN_ID: &str = "00000000-0000-4000-8000-000000000001";
const FORGED_ASKER: &str = "another-device";
const FORGED_MOMENT: &str = "2020-01-02T03:04:05Z";
const CHANGED_REQUEST: &str = "this request changed after it was shown, so \
     look at it again before you decide";
const SWAPS: [AnswerChange; 5] = [
    swap_actions,
    swap_whole_requests,
    forge_every_run,
    forge_every_asker,
    forge_every_moment,
];

fn swap_field(approvals: &mut Value, field: &str) {
    let first = approvals[0][field].clone();
    let second = approvals[1][field].clone();
    approvals[0][field] = second;
    approvals[1][field] = first;
}

fn swap_actions(approvals: &mut Value) {
    swap_field(approvals, "action");
}

fn swap_whole_requests(approvals: &mut Value) {
    swap_field(approvals, "id");
}

fn forge_field(approvals: &mut Value, field: &str, forged: &str) {
    for approval in approvals.as_array_mut().into_iter().flatten() {
        approval[field] = json!(forged);
    }
}

fn forge_every_run(approvals: &mut Value) {
    forge_field(approvals, "run_id", FORGED_RUN_ID);
}

fn forge_every_asker(approvals: &mut Value) {
    forge_field(approvals, "requested_by", FORGED_ASKER);
}

fn forge_every_moment(approvals: &mut Value) {
    forge_field(approvals, "requested_at", FORGED_MOMENT);
}

fn ask_to_deploy(device: &TestDevice, target: &str) -> Result<String, String> {
    let created = device.run(&json!({
        "command": "create_approval",
        "run_id": null,
        "action": { "kind": "deploy", "target": target },
    }))?;
    read_text(&created, "/id")
}

fn list_approvals(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "list_approvals" }))
}

fn open_desk_with_two_requests(
    targets: &(String, String),
) -> Result<(TamperedDesk, [String; 2]), String> {
    let desk = TamperedDesk::open()?;
    let first = ask_to_deploy(&desk.approver, &targets.0)?;
    let second = ask_to_deploy(&desk.approver, &targets.1)?;
    Ok((desk, [first, second]))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(APPROVAL_CASES))]

    #[test]
    fn test_decide_approval_property_a_changed_request_is_not_signed(
        targets in (TARGET_PATTERN, TARGET_PATTERN),
        decision in prop::sample::select(DECISION_NAMES.to_vec()),
    ) {
        prop_assume!(targets.0 != targets.1);
        let (desk, approval_ids) =
            open_desk_with_two_requests(&targets).map_err(fail)?;
        let shown = list_approvals(&desk.approver).map_err(fail)?;

        for change in SWAPS {
            desk.server.change_answers(ChangedRoute {
                route_start: APPROVALS_ROUTE,
                change,
            });
            for approval_id in &approval_ids {
                let decide =
                    describe_shown_decision(&shown, approval_id, decision);
                let outcome = desk.approver.run(&decide);
                prop_assert_eq!(outcome, Err(CHANGED_REQUEST.to_owned()));
            }
            desk.server.answer_honestly();
        }
        let still_listed = list_approvals(&desk.approver).map_err(fail)?;
        prop_assert_eq!(&still_listed["waiting_count"], &json!(2));
    }

    #[test]
    fn test_decide_approval_property_an_unchanged_request_is_decided(
        targets in (TARGET_PATTERN, TARGET_PATTERN),
        decision in prop::sample::select(DECISION_NAMES.to_vec()),
    ) {
        let (desk, [first, _second]) =
            open_desk_with_two_requests(&targets).map_err(fail)?;
        let shown = list_approvals(&desk.approver).map_err(fail)?;

        let decide = describe_shown_decision(&shown, &first, decision);
        let outcome = desk.approver.run(&decide);

        prop_assert_eq!(outcome, Ok(Value::Null));
        let after = list_approvals(&desk.approver).map_err(fail)?;
        prop_assert_eq!(&after["waiting_count"], &json!(1));
    }

    #[test]
    fn test_decide_approval_property_a_falsely_shown_request_is_not_signed(
        targets in (TARGET_PATTERN, TARGET_PATTERN),
        decision in prop::sample::select(DECISION_NAMES.to_vec()),
    ) {
        prop_assume!(targets.0 != targets.1);
        let (desk, [first, _second]) =
            open_desk_with_two_requests(&targets).map_err(fail)?;
        desk.server.change_answers(ChangedRoute {
            route_start: APPROVALS_ROUTE,
            change: swap_actions,
        });
        let shown = list_approvals(&desk.approver).map_err(fail)?;
        desk.server.answer_honestly();

        let decide = describe_shown_decision(&shown, &first, decision);
        let outcome = desk.approver.run(&decide);

        prop_assert_eq!(outcome, Err(CHANGED_REQUEST.to_owned()));
        let still_listed = list_approvals(&desk.approver).map_err(fail)?;
        prop_assert_eq!(&still_listed["waiting_count"], &json!(2));
    }
}
