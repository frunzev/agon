use std::fs;

use agon_modules::agents::AgentKind;
use agon_modules::tasks::{
    OUTCOME_REMINDER, RunAssignment, RunEvent, RunOutcome,
    compose_outcome_request,
};
use agon_modules::workflows::{Workflow, list_step_choices};
use agon_shared::policies::ApprovalPolicy;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_task::device::runner::step::outcome_execution_tests::{
    CHOICES, reported_outcomes, review_doer, review_workflow,
};
use crate::run_task::device::runner::step::workflows::{agent_id, agent_name};
use crate::support::runner::approval_strategies::any_policy;
use crate::support::runner::assignments::{
    assignment_for, follow_up_with, task_for,
};
use crate::support::runner::event_queries::{chat_texts, log_texts};
use crate::support::runner::executor_support::RUN_NUMBER;
use crate::support::runner::fake_agent::{
    AgentFolders, local_configuration, prepare_agent_folders, read_calls,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::quiet_server_execution::{
    QuietRun, execute_on_server,
};
use crate::support::runner::support::{TestResult, to_case_error};

const EXECUTION_CASES: u32 = 8;
const REVIEW_TASK: &str = "step-0\nplease-outcome-approved";
const LONG_REVIEW_TASK: &str = "step-0\nplease-work\nplease-outcome-approved";
const SILENT_REVIEW_TASK: &str = "step-0";
const LATE_MESSAGE: &str = "late-word\nplease-outcome-approved";
const WORKING_REPLY: &str = "working on step-0";
const TURN_END_LOG: &str = "Finished";
const KEPT_SESSION: &str = "session-step-0";
const LOST_SESSION: &str = "lost-step-0";
const PROMPT_FILE_PREFIX: &str = "prompt-";
const REMINDED_OUTCOME_FILE: &str = "reminded-outcome.txt";
const REQUEST_HEADING: &str = "## Outcome";

#[derive(Clone, Copy, Debug)]
enum WritingMoment {
    WhileWorking,
    AfterTheTurn,
    InTheKeptSession,
    InALostSession,
}

#[derive(Clone, Copy, Debug)]
struct Reviewer {
    agent: AgentKind,
    policy: ApprovalPolicy,
}

#[derive(Debug)]
struct ReviewedChange {
    outcome: RunOutcome,
    calls: Vec<String>,
    told_texts: Vec<String>,
    events: Vec<RunEvent>,
}

fn any_reviewer() -> impl Strategy<Value = Reviewer> {
    let agents = select(vec![AgentKind::ClaudeCode, AgentKind::Codex]);
    (agents, any_policy())
        .prop_map(|(agent, policy)| Reviewer { agent, policy })
}

fn any_moment_in_a_session() -> impl Strategy<Value = WritingMoment> {
    select(vec![
        WritingMoment::WhileWorking,
        WritingMoment::AfterTheTurn,
        WritingMoment::InTheKeptSession,
    ])
}

fn any_moment() -> impl Strategy<Value = WritingMoment> {
    prop_oneof![
        3 => any_moment_in_a_session(),
        1 => Just(WritingMoment::InALostSession),
    ]
}

fn plan_review(moment: WritingMoment) -> Workflow {
    match moment {
        WritingMoment::WhileWorking => review_workflow(LONG_REVIEW_TASK),
        WritingMoment::AfterTheTurn
        | WritingMoment::InTheKeptSession
        | WritingMoment::InALostSession => review_workflow(REVIEW_TASK),
    }
}

fn any_talk() -> impl Strategy<Value = (WritingMoment, Workflow)> {
    (any_moment(), any::<bool>()).prop_map(|(moment, has_outcomes)| {
        let mut workflow = plan_review(moment);
        for connection in &mut workflow.connections {
            if !has_outcomes {
                connection.condition = None;
            }
        }
        (moment, workflow)
    })
}

fn assign_review(
    reviewer: Reviewer,
    workflow: &Workflow,
) -> TestResult<RunAssignment> {
    let mut workflow = workflow.clone();
    workflow.agents[0].kind = Some(reviewer.agent);
    workflow.agents[0].approval_policy = Some(reviewer.policy);
    let task = task_for(RUN_NUMBER, "Review the change", review_doer());
    let mut assignment =
        assignment_for(task, Some(workflow), Vec::new(), RUN_NUMBER)?;
    assignment.step_name = agent_name(0);
    Ok(assignment)
}

fn read_told_texts(folders: &AgentFolders) -> TestResult<Vec<String>> {
    let mut told_texts = Vec::new();
    for record in fs::read_dir(&folders.records)? {
        let record = record?;
        let file_name = record.file_name().to_string_lossy().into_owned();
        if file_name.starts_with(PROMPT_FILE_PREFIX) {
            told_texts.push(fs::read_to_string(record.path())?);
        }
    }
    Ok(told_texts)
}

fn review_on(
    server: FakeServer,
    assignment: RunAssignment,
    reminded_outcome: &str,
) -> TestResult<ReviewedChange> {
    let folders = prepare_agent_folders()?;
    let reminder_file = folders.records.join(REMINDED_OUTCOME_FILE);
    fs::write(reminder_file, reminded_outcome)?;
    let configuration = local_configuration(&folders, 1)?;
    let run_id = assignment.run.id;
    let QuietRun { server, outcome } =
        execute_on_server(server, &configuration, assignment)?;
    Ok(ReviewedChange {
        outcome,
        calls: read_calls(&folders)?,
        told_texts: read_told_texts(&folders)?,
        events: server.events_of(run_id),
    })
}

fn write_to_reviewer(
    assignment: RunAssignment,
    moment: WritingMoment,
    message: &str,
) -> TestResult<ReviewedChange> {
    let awaited_log_text = match moment {
        WritingMoment::WhileWorking => Some(WORKING_REPLY),
        WritingMoment::AfterTheTurn => Some(TURN_END_LOG),
        WritingMoment::InTheKeptSession | WritingMoment::InALostSession => {
            None
        }
    };
    let session = match moment {
        WritingMoment::WhileWorking | WritingMoment::AfterTheTurn => None,
        WritingMoment::InTheKeptSession => Some(KEPT_SESSION),
        WritingMoment::InALostSession => Some(LOST_SESSION),
    };

    let mut assignment = assignment;
    if let Some(session) = session {
        assignment.run.agent_session = Some(session.to_owned());
        assignment.follow_up = follow_up_with(Some(0));
    }
    let server = FakeServer::with_queue(Vec::new());
    let server = match awaited_log_text {
        Some(log_text) => {
            server.with_user_messages_once_logged(log_text, &[message])
        }
        None => server.with_user_messages(&[message]),
    };
    review_on(server, assignment, CHOICES[0])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EXECUTION_CASES))]

    #[test]
    fn test_invoke_agent_property_every_text_asks_for_the_outcome_once(
        reviewer in any_reviewer(),
        (moment, workflow) in any_talk(),
    ) {
        let assignment =
            assign_review(reviewer, &workflow).map_err(to_case_error)?;

        let review = write_to_reviewer(assignment, moment, LATE_MESSAGE)
            .map_err(to_case_error)?;

        let choices = list_step_choices(&workflow, agent_id(0));
        let request = compose_outcome_request(&choices);
        let hears_message = review
            .told_texts
            .iter()
            .any(|text| text.contains(LATE_MESSAGE));
        prop_assert_eq!(review.outcome, RunOutcome::Finished);
        prop_assert!(hears_message, "{:?}", review.told_texts);
        for text in &review.told_texts {
            let request_count = text.matches(&request).count();
            let expected_count = usize::from(!choices.is_empty());
            prop_assert_eq!(request_count, expected_count, "{}", text);
            prop_assert_eq!(text.ends_with(&request), !choices.is_empty());
        }
        for text in chat_texts(&review.events) {
            prop_assert!(!text.contains(REQUEST_HEADING), "{}", text);
        }
        for text in log_texts(&review.events) {
            prop_assert!(!text.contains(REQUEST_HEADING), "{}", text);
        }
    }

    #[test]
    fn test_answer_user_messages_property_a_command_goes_alone(
        reviewer in any_reviewer(),
        moment in any_moment_in_a_session(),
        command in "/[a-z]{3,10}",
    ) {
        let assignment = assign_review(reviewer, &plan_review(moment))
            .map_err(to_case_error)?;

        let review = write_to_reviewer(assignment, moment, &command)
            .map_err(to_case_error)?;

        let expected_outcomes = vec![Some(CHOICES[0].to_owned())];
        prop_assert_eq!(review.outcome, RunOutcome::Finished);
        prop_assert_eq!(reported_outcomes(&review.events), expected_outcomes);
        prop_assert!(review.told_texts.contains(&command));
        let is_reminded = review
            .told_texts
            .iter()
            .any(|text| text.starts_with(OUTCOME_REMINDER));
        prop_assert!(is_reminded, "{:?}", review.told_texts);
    }

    #[test]
    fn test_answer_user_messages_property_a_missing_outcome_is_asked_once(
        reviewer in any_reviewer(),
        reminded_outcome in select(vec!["", CHOICES[0], CHOICES[1]]),
    ) {
        let workflow = review_workflow(SILENT_REVIEW_TASK);
        let assignment =
            assign_review(reviewer, &workflow).map_err(to_case_error)?;
        let server = FakeServer::with_queue(Vec::new());

        let review = review_on(server, assignment, reminded_outcome)
            .map_err(to_case_error)?;

        let mut expected_outcomes = Vec::new();
        if !reminded_outcome.is_empty() {
            expected_outcomes.push(Some(reminded_outcome.to_owned()));
        }
        let expected_ending = if reminded_outcome.is_empty() {
            RunOutcome::Failed
        } else {
            RunOutcome::Finished
        };
        prop_assert_eq!(review.outcome, expected_ending);
        prop_assert_eq!(reported_outcomes(&review.events), expected_outcomes);
        prop_assert_eq!(review.calls.len(), 2, "{:?}", review.calls);
    }
}
