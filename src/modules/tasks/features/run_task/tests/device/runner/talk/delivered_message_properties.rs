use std::sync::Arc;

use agon_modules::tasks::{RunEvent, RunOutcome};
use agon_shared::policies::ApprovalPolicy;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;

use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::count_read_messages;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::{TestResult, to_case_error};

const DELIVERY_CASES: u32 = 4;
const WORKING_TITLE: &str = "long-job";
const WORKING_TEXT: &str = "working on it";
const READ_NEXT_LINE: &str = "IFS= read -r next_line";

fn deliver_while_working(
    texts: &[String],
) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
    let approval_policy = ApprovalPolicy::AskBeforeRiskyActions;
    let scenario = ClaudeScenario::in_project(WORKING_TITLE, approval_policy)?;
    let mut agent = ScriptedAgent::following_steps(scenario)?;
    agent.read_prompt();
    agent.say(WORKING_TEXT);
    agent.run_shell(READ_NEXT_LINE);
    agent.print_line(&json!({
        "type": "control_response",
        "response": {
            "subtype": "success",
            "request_id": format!("interrupt-{}", texts.len()),
        },
    }));
    agent.finish();
    agent.run_shell(READ_NEXT_LINE);
    agent.finish();

    let mut messages = Vec::new();
    for text in texts {
        messages.push(text.as_str());
    }
    let server = FakeServer::with_queue(Vec::new())
        .with_user_messages_once_logged(WORKING_TEXT, &messages);
    let server = Arc::new(server);
    let outcome = agent.run_on(&server)?;
    let events = server.events_of(agent.scenario.assignment.run.id);
    Ok((outcome, events))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DELIVERY_CASES))]

    #[test]
    fn test_relay_answering_permissions_property_a_delivered_message_is_read(
        texts in vec("[a-z]{1,12}", 1..4),
    ) {
        let (outcome, events) =
            deliver_while_working(&texts).map_err(to_case_error)?;

        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert_eq!(count_read_messages(&events), vec![texts.len()]);
    }
}
