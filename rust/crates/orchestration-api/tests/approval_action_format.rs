use orchestration_api::work::CreateApprovalRequest;
use orchestration_core::approval::{
    ApprovalAction, UNLABELLED_COMMAND_SUMMARY,
};
use orchestration_core::identifiers::{ApprovalId, RunId};
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

proptest! {
    #[test]
    fn test_approval_action_property_run_command_keeps_its_wire_shape(
        tool in "\\PC{0,20}",
        summary in "\\PC{0,80}",
        command in "\\PC{0,200}",
    ) {
        let action = ApprovalAction::RunCommand {
            tool: tool.clone(),
            summary: summary.clone(),
            command: command.clone(),
        };

        let encoded_action = serde_json::to_value(&action).ok();
        let decoded_action = encoded_action
            .clone()
            .and_then(|encoded| serde_json::from_value(encoded).ok());

        let expected_action: Value = json!({
            "kind": "run_command",
            "tool": tool,
            "summary": summary,
            "command": command,
        });
        prop_assert_eq!(encoded_action, Some(expected_action));
        prop_assert_eq!(decoded_action, Some(action));
    }

    #[test]
    fn test_create_approval_request_property_the_older_form_has_no_id(
        approval_number in any::<u128>(),
        run_number in any::<u128>(),
        tool in "\\PC{0,20}",
        summary in "\\PC{0,80}",
        command in "\\PC{0,200}",
    ) {
        let request = CreateApprovalRequest {
            id: Some(ApprovalId(Uuid::from_u128(approval_number))),
            run_id: Some(RunId(Uuid::from_u128(run_number))),
            action: ApprovalAction::RunCommand { tool, summary, command },
        };
        let older_form =
            json!({"run_id": request.run_id, "action": request.action});

        let encoded_request = serde_json::to_value(&request)?;
        let read_again: CreateApprovalRequest =
            serde_json::from_value(encoded_request)?;
        let read_from_older_runner: CreateApprovalRequest =
            serde_json::from_value(older_form)?;

        prop_assert_eq!(&read_again, &request);
        let without_id = CreateApprovalRequest { id: None, ..request };
        prop_assert_eq!(read_from_older_runner, without_id);
    }

    #[test]
    fn test_approval_action_property_stored_command_reads_without_summary(
        tool in "\\PC{0,20}",
        command in "\\PC{0,200}",
    ) {
        let stored_action =
            json!({"kind": "run_command", "tool": tool, "command": command});

        let decoded_action: Option<ApprovalAction> =
            serde_json::from_value(stored_action).ok();

        let expected_action = ApprovalAction::RunCommand {
            tool,
            summary: UNLABELLED_COMMAND_SUMMARY.to_string(),
            command,
        };
        prop_assert_eq!(decoded_action, Some(expected_action));
    }
}
