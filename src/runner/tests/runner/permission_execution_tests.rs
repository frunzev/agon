use std::fs;

use agon_shared::policies::ApprovalPolicy;
use orchestration_api::work::{CreateApprovalRequest, RunAssignment};
use orchestration_core::approval::{ApprovalAction, ApprovalDecision};
use orchestration_core::run::StepStatus;
use orchestration_core::task::Task;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::approval_strategies::{any_decision, any_policy};
use crate::assignments::{assignment_for, claude_task};
use crate::event_queries::step_statuses;
use crate::executor_support::{
    RUN_NUMBER, STEP_NAME, execute_in_folders, finish_in_folders,
    server_answering, server_cancelling_at_approval, step_status_pairs,
};
use crate::fake_agent::{AgentFolders, prepare_agent_folders, read_calls};
use crate::support::{TestResult, to_case_error};

const ASKING_TITLE: &str = "check-tests\nplease-ask";
const AGENT_NAME: &str = "check-tests";
const ASKED_COMMAND: &str = "npm test";
const ASKED_SUMMARY: &str = "Run the tests";
const DENIED_MESSAGE: &str = "The person denied this command.";

struct PermissionScenario {
    folders: AgentFolders,
    assignment: RunAssignment,
}

fn prepare_scenario(
    approval_policy: ApprovalPolicy,
) -> TestResult<PermissionScenario> {
    let folders = prepare_agent_folders()?;
    let task = Task {
        approval_policy: Some(approval_policy),
        ..claude_task(RUN_NUMBER, ASKING_TITLE)
    };
    let assignment = assignment_for(task, None, Vec::new(), RUN_NUMBER)?;
    Ok(PermissionScenario {
        folders,
        assignment,
    })
}

fn read_agent_answer(folders: &AgentFolders) -> TestResult<Option<Value>> {
    let answer_file = format!("answer-{AGENT_NAME}.txt");
    let answer_path = folders.records.join(answer_file);
    if !answer_path.exists() {
        return Ok(None);
    }
    let answer_text = fs::read_to_string(answer_path)?;
    Ok(Some(serde_json::from_str(&answer_text)?))
}

fn expected_command_request(
    scenario: &PermissionScenario,
) -> Vec<CreateApprovalRequest> {
    vec![CreateApprovalRequest {
        id: None,
        run_id: Some(scenario.assignment.run.id),
        action: ApprovalAction::RunCommand {
            tool: "Bash".to_string(),
            summary: ASKED_SUMMARY.to_string(),
            command: ASKED_COMMAND.to_string(),
        },
    }]
}

fn expected_answer(decision: ApprovalDecision) -> Value {
    let behavior = match decision {
        ApprovalDecision::Approved => json!({
            "behavior": "allow",
            "updatedInput": {"command": ASKED_COMMAND},
        }),
        ApprovalDecision::Denied => json!({
            "behavior": "deny",
            "message": DENIED_MESSAGE,
        }),
    };
    json!({
        "type": "control_response",
        "response": {
            "subtype": "success",
            "request_id": format!("ask-{AGENT_NAME}"),
            "response": behavior,
        },
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn an_approved_command_lets_the_agent_carry_on() -> TestResult<()> {
    let scenario = prepare_scenario(ApprovalPolicy::AskBeforeRiskyActions)?;
    let server = server_answering(ApprovalDecision::Approved);

    let PermissionScenario {
        folders,
        assignment,
        ..
    } = &scenario;
    let outcome = execute_in_folders(folders, assignment, &server).await?;

    let events = server.events_of(scenario.assignment.run.id);
    let expected_statuses = step_status_pairs(&[
        StepStatus::Running,
        StepStatus::WaitingForApproval,
        StepStatus::Running,
        StepStatus::Done,
    ]);
    let expected = expected_answer(ApprovalDecision::Approved);
    assert_eq!(outcome, RunOutcome::Finished);
    let expected_requests = expected_command_request(&scenario);
    assert_eq!(server.approval_requests(), expected_requests);
    assert_eq!(read_agent_answer(&scenario.folders)?, Some(expected));
    assert_eq!(step_statuses(&events), expected_statuses);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_denied_command_tells_the_agent_why() -> TestResult<()> {
    let scenario = prepare_scenario(ApprovalPolicy::AskBeforeRiskyActions)?;
    let server = server_answering(ApprovalDecision::Denied);

    let PermissionScenario {
        folders,
        assignment,
        ..
    } = &scenario;
    let outcome = execute_in_folders(folders, assignment, &server).await?;

    let expected = expected_answer(ApprovalDecision::Denied);
    assert_eq!(outcome, RunOutcome::Finished);
    let expected_requests = expected_command_request(&scenario);
    assert_eq!(server.approval_requests(), expected_requests);
    assert_eq!(read_agent_answer(&scenario.folders)?, Some(expected));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_while_a_command_waits_stops_the_agent() -> TestResult<()> {
    let scenario = prepare_scenario(ApprovalPolicy::AskBeforeRiskyActions)?;
    let server = server_cancelling_at_approval();

    let PermissionScenario {
        folders,
        assignment,
        ..
    } = &scenario;
    let outcome = execute_in_folders(folders, assignment, &server).await?;

    let events = server.events_of(scenario.assignment.run.id);
    let waiting = (STEP_NAME.to_string(), StepStatus::WaitingForApproval);
    assert_eq!(outcome, RunOutcome::Cancelled);
    assert_eq!(read_agent_answer(&scenario.folders)?, None);
    assert_eq!(step_statuses(&events).last(), Some(&waiting));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn a_silent_agent_never_raises_a_command_approval() -> TestResult<()> {
    let scenario = prepare_scenario(ApprovalPolicy::NeverAsk)?;
    let server = server_answering(ApprovalDecision::Denied);

    let PermissionScenario {
        folders,
        assignment,
        ..
    } = &scenario;
    let outcome = execute_in_folders(folders, assignment, &server).await?;

    assert_eq!(outcome, RunOutcome::Finished);
    let no_requests: Vec<CreateApprovalRequest> = Vec::new();
    assert_eq!(server.approval_requests(), no_requests);
    assert_eq!(read_agent_answer(&scenario.folders)?, None);
    assert_eq!(read_calls(&scenario.folders)?, vec!["check-tests none"]);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_execute_property_commands_are_asked_about_only_when_asking(
        approval_policy in any_policy(),
        decision in any_decision(),
    ) {
        let scenario =
            prepare_scenario(approval_policy).map_err(to_case_error)?;
        let server = server_answering(decision);

        let outcome = finish_in_folders(
            &scenario.folders,
            &scenario.assignment,
            &server,
        )?;

        let asks = approval_policy == ApprovalPolicy::AskBeforeRiskyActions;
        let answer =
            read_agent_answer(&scenario.folders).map_err(to_case_error)?;
        let expected_answer = asks.then(|| expected_answer(decision));
        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert_eq!(server.approval_requests().len(), usize::from(asks));
        prop_assert_eq!(answer, expected_answer);
    }
}
