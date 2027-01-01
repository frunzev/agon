use agon_modules::tasks::{
    ChatAuthor, ChatMessage, Run, RunAssignment, StepFolders,
    compose_assignment_prompt, plan_assigned_step,
};
use agon_modules::workflows::Workflow;
use chrono::DateTime;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::run_task::device::runner::step::loop_runs::{
    DRAFT_INDEX, GATE_INDEX, LOOP_OUTCOME, finish_step, gate_loop_assignment,
    gate_loop_workflow,
};
use crate::run_task::device::runner::step::workflows::agent_name;
use crate::support::runner::assignments::{
    claude_assignment, follow_up_with, log_line_of,
};
use crate::support::runner::chat_messages::{
    any_chat_author, chat_message_by,
};
use crate::support::runner::executor_support::RUN_NUMBER;
use crate::support::runner::support::{TestResult, to_case_error};

const EARLIER_ROUNDS_HEADING: &str = "## This step's earlier rounds";
const ROUND_HEADING_PREFIX: &str = "### Round ";
const CONVERSATION_HEADING: &str = "## The conversation so far\n\
    An agent worked on this before you.";
const UNREAD_MESSAGES_HEADING: &str = "## Messages from the person";
const OTHER_STEP_NAME: &str = "another step";
const MOST_MESSAGES: usize = 8;
const TALK_CASES: u32 = 64;
const LARGEST_ROUND_LIMIT: u32 = 4;
const VERDICT_PATTERN: &str = "[a-z]{1,8}( [a-z]{1,8}){0,3}";
const DRAFT_RESULT: &str = "Drafted it.";

#[derive(Clone, Debug)]
struct LoopedGate {
    round_limit: u32,
    earlier_verdicts: Vec<String>,
}

fn any_looped_gate() -> impl Strategy<Value = LoopedGate> {
    (1..=LARGEST_ROUND_LIMIT).prop_flat_map(|round_limit| {
        let most_earlier_rounds =
            usize::try_from(round_limit).unwrap_or_default();
        let verdicts = vec(VERDICT_PATTERN, 1..=most_earlier_rounds);
        verdicts.prop_map(move |earlier_verdicts| LoopedGate {
            round_limit,
            earlier_verdicts,
        })
    })
}

fn any_chat() -> impl Strategy<Value = Vec<ChatMessage>> {
    let message_parts = (any_chat_author(), any::<bool>());
    vec(message_parts, 0..MOST_MESSAGES).prop_map(|chat_parts| {
        let mut chat = Vec::new();
        for (number, (author, is_read)) in chat_parts.into_iter().enumerate() {
            let text = format!("message-{number}");
            chat.push(ChatMessage {
                read_at: is_read.then_some(DateTime::UNIX_EPOCH),
                ..chat_message_by(author, &text)
            });
        }
        chat
    })
}

fn any_partly_read_chat() -> impl Strategy<Value = Vec<ChatMessage>> {
    let authors = vec(any_chat_author(), 0..MOST_MESSAGES);
    (authors, 0..MOST_MESSAGES).prop_map(|(authors, read_messages)| {
        let mut chat = Vec::new();
        let mut person_messages = 0;
        for (number, author) in authors.into_iter().enumerate() {
            let is_from_person = author == ChatAuthor::You;
            person_messages += usize::from(is_from_person);
            let is_read = is_from_person && person_messages <= read_messages;
            chat.push(ChatMessage {
                read_at: is_read.then_some(DateTime::UNIX_EPOCH),
                ..chat_message_by(author, &format!("message-{number}"))
            });
        }
        chat
    })
}

fn list_expected_talk(
    chat: &[ChatMessage],
    answered: Option<usize>,
) -> Vec<String> {
    let mut earlier_talk = Vec::new();
    let mut unread_messages = Vec::new();
    let mut person_messages = 0;
    for message in chat {
        let is_from_person = message.author == ChatAuthor::You;
        person_messages += usize::from(is_from_person);
        if answered.is_some_and(|answered| person_messages > answered) {
            break;
        }
        if is_from_person && message.read_at.is_none() {
            unread_messages.push(message.text.clone());
        } else if message.author != ChatAuthor::Tool
            && unread_messages.is_empty()
        {
            earlier_talk.push(message.text.clone());
        }
    }

    let mut talk = Vec::new();
    if !earlier_talk.is_empty() {
        talk.push(CONVERSATION_HEADING.to_owned());
        talk.extend(earlier_talk);
    }
    if !unread_messages.is_empty() {
        talk.push(UNREAD_MESSAGES_HEADING.to_owned());
        talk.extend(unread_messages);
    }
    talk
}

fn finish_draft(run: &Run, workflow: &Workflow) -> TestResult<Run> {
    let draft_name = agent_name(DRAFT_INDEX);
    finish_step(run, workflow, &draft_name, DRAFT_RESULT, None)
}

fn finish_gate(
    run: &Run,
    workflow: &Workflow,
    verdict: &str,
) -> TestResult<Run> {
    let gate_name = agent_name(GATE_INDEX);
    finish_step(run, workflow, &gate_name, verdict, Some(LOOP_OUTCOME))
}

fn gate_assignment_after(gate: &LoopedGate) -> TestResult<RunAssignment> {
    let workflow = gate_loop_workflow(gate.round_limit);
    let mut assignment = gate_loop_assignment(gate.round_limit)?;
    let mut run = assignment.run.clone();
    for verdict in &gate.earlier_verdicts {
        run = finish_draft(&run, &workflow)?;
        run = finish_gate(&run, &workflow, verdict)?;
    }
    run = finish_draft(&run, &workflow)?;
    assignment.run = run;
    assignment.step_name = agent_name(GATE_INDEX);
    Ok(assignment)
}

fn prompt_for(
    assignment: &RunAssignment,
    newer_commits_sections: &[String],
) -> TestResult<String> {
    let step = plan_assigned_step(assignment)?;
    Ok(compose_assignment_prompt(
        &step,
        assignment,
        StepFolders {
            names: &[],
            sections: newer_commits_sections,
            are_in_sandbox: false,
        },
        &[],
    ))
}

fn find_in_order(text: &str, parts: &[String]) -> bool {
    let mut searched_from = 0;
    for part in parts {
        let Some(found_at) = text[searched_from..].find(part.as_str()) else {
            return false;
        };
        searched_from += found_at + part.len();
    }
    true
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_compose_assignment_prompt_property_tells_the_round_and_history(
        gate in any_looped_gate(),
    ) {
        let assignment =
            gate_assignment_after(&gate).map_err(to_case_error)?;

        let prompt = prompt_for(&assignment, &[]).map_err(to_case_error)?;

        let current_round = gate.earlier_verdicts.len() + 1;
        let round_count = gate.round_limit + 1;
        let round_sentence = format!(
            "{EARLIER_ROUNDS_HEADING}\nThis is round {current_round} of \
             {round_count} of this step."
        );
        prop_assert!(prompt.contains(&round_sentence), "{}", prompt);
        let mut entries = vec![round_sentence];
        for (index, verdict) in gate.earlier_verdicts.iter().enumerate() {
            entries.push(format!(
                "{ROUND_HEADING_PREFIX}{}\nOutcome: {LOOP_OUTCOME}\n{verdict}",
                index + 1
            ));
        }
        prop_assert!(find_in_order(&prompt, &entries), "{}", prompt);
        let listed_rounds = prompt.matches(ROUND_HEADING_PREFIX).count();
        prop_assert_eq!(listed_rounds, gate.earlier_verdicts.len());
    }

    #[test]
    fn test_compose_assignment_prompt_property_tells_of_newer_commits_first(
        gate in any_looped_gate(),
        sections in vec("## Newer commits\n[a-z]{9}", 0..3),
    ) {
        let assignment =
            gate_assignment_after(&gate).map_err(to_case_error)?;

        let prompt =
            prompt_for(&assignment, &sections).map_err(to_case_error)?;

        let mut expected_order = sections;
        expected_order.push(EARLIER_ROUNDS_HEADING.to_owned());
        prop_assert!(find_in_order(&prompt, &expected_order), "{}", prompt);
    }

    #[test]
    fn test_compose_assignment_prompt_property_hands_over_unread_messages(
        chat in any_chat(),
        answered in proptest::option::of(0..MOST_MESSAGES),
    ) {
        let mut assignment = claude_assignment(RUN_NUMBER, "Fix it")
            .map_err(to_case_error)?;
        assignment.run.log = vec![log_line_of(OTHER_STEP_NAME)];
        assignment.run.chat.clone_from(&chat);
        assignment.follow_up = follow_up_with(answered);

        let prompt = prompt_for(&assignment, &[]).map_err(to_case_error)?;

        let mut handed_over = Vec::new();
        let mut person_message_count = 0;
        for message in chat {
            let is_from_person = message.author == ChatAuthor::You;
            let is_left_for_the_follow_up = answered
                .is_some_and(|answered| person_message_count >= answered);
            person_message_count += usize::from(is_from_person);
            let is_handed_over = is_from_person
                && message.read_at.is_none()
                && !is_left_for_the_follow_up;
            prop_assert_eq!(prompt.contains(&message.text), is_handed_over);
            if is_handed_over {
                handed_over.push(message.text);
            }
        }
        let has_heading = prompt.contains(UNREAD_MESSAGES_HEADING);
        prop_assert_eq!(has_heading, !handed_over.is_empty());
        prop_assert!(find_in_order(&prompt, &handed_over), "{}", prompt);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TALK_CASES))]

    #[test]
    fn test_compose_assignment_prompt_property_a_new_agent_knows_the_talk(
        chat in any_partly_read_chat(),
        answered in proptest::option::of(0..MOST_MESSAGES),
    ) {
        let has_person_written =
            chat.iter().any(|message| message.author == ChatAuthor::You);
        prop_assume!(has_person_written);
        let mut assignment = claude_assignment(RUN_NUMBER, "Fix it")
            .map_err(to_case_error)?;
        assignment.run.log = vec![log_line_of(&assignment.step_name)];
        assignment.run.chat.clone_from(&chat);
        assignment.follow_up = follow_up_with(answered);

        let prompt = prompt_for(&assignment, &[]).map_err(to_case_error)?;

        let talk = list_expected_talk(&chat, answered);
        prop_assert!(find_in_order(&prompt, &talk), "{}", prompt);
        for message in &chat {
            let told_times = prompt.matches(&message.text).count();
            let is_expected = talk.contains(&message.text);
            prop_assert_eq!(told_times, usize::from(is_expected));
        }
    }
}
