use agon_modules::tasks::{
    ChatAuthor, ChatMessage, RunOutcome, retell_conversation,
};
use agon_shared::policies::ApprovalPolicy;
use chrono::DateTime;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::support::runner::approval_strategies::any_policy;
use crate::support::runner::assignments::{
    claude_assignment, follow_up_with, log_line_of,
};
use crate::support::runner::chat_messages::{
    any_chat_author, chat_message_by,
};
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::event_queries::{chat_texts, failure_reasons};
use crate::support::runner::executor_support::{
    RUN_NUMBER, execute_with_git_pusher,
};
use crate::support::runner::fake_agent::{
    local_configuration, prepare_agent_folders, read_calls, read_prompt,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::support::{TestResult, to_case_error};

const LOST_SESSION: &str = "lost-session";
const KNOWN_SESSION: &str = "known-session";
const EXECUTION_CASES: u32 = 4;
const LONGEST_PROMPT: usize = 70_000;
const LONGEST_RETOLD: usize = 60_000;
const LEFT_OUT_WORDS: &str = "left out";

#[derive(Debug)]
struct RestartedChat {
    outcome: RunOutcome,
    calls: Vec<String>,
    prompt: String,
    failures: Vec<String>,
    replies: Vec<String>,
}

fn any_chat() -> impl Strategy<Value = Vec<ChatMessage>> {
    vec(any_chat_author(), 0..8).prop_map(|authors| {
        let mut chat = Vec::new();
        for (number, author) in authors.into_iter().enumerate() {
            chat.push(chat_message_by(author, &format!("message-{number}")));
        }
        chat
    })
}

fn write_after_loss(
    title: &str,
    earlier: &str,
    newest: &str,
    policy: ApprovalPolicy,
) -> TestResult<RestartedChat> {
    let folders = prepare_agent_folders()?;
    let configuration = local_configuration(&folders, 1)?;
    let mut assignment = claude_assignment(RUN_NUMBER, title)?;
    assignment.task.approval_policy = Some(policy);
    assignment.run.agent_session = Some(LOST_SESSION.to_owned());
    assignment.run.log = vec![log_line_of(&assignment.step_name)];
    assignment.run.chat = vec![ChatMessage {
        read_at: Some(DateTime::UNIX_EPOCH),
        ..chat_message_by(ChatAuthor::You, earlier)
    }];
    assignment.follow_up = follow_up_with(Some(1));
    let run_id = assignment.run.id;
    let server = FakeServer::with_queue(Vec::new())
        .with_user_messages(&[earlier, newest]);
    let server = std::sync::Arc::new(server);

    let runtime = tokio::runtime::Runtime::new()?;
    let outcome = runtime.block_on(execute_with_git_pusher(
        &server,
        &configuration,
        assignment,
    ))?;

    let events = server.events_of(run_id);
    Ok(RestartedChat {
        outcome,
        calls: read_calls(&folders)?,
        prompt: read_prompt(&folders, title)?,
        failures: failure_reasons(&events),
        replies: chat_texts(&events),
    })
}

proptest! {
    #[test]
    fn test_retell_conversation_property_tells_all_answered_messages(
        chat in any_chat(),
        answered in 0_usize..8,
    ) {
        let retold = retell_conversation(&chat, answered).unwrap_or_default();

        let mut person_messages = 0;
        let mut searched_from = 0;
        for message in &chat {
            person_messages += usize::from(message.author == ChatAuthor::You);
            let is_told = message.author != ChatAuthor::Tool
                && person_messages <= answered;
            let found = retold[searched_from..].find(&message.text);
            prop_assert_eq!(found.is_some(), is_told, "{}", retold);
            searched_from += found.unwrap_or_default();
        }
    }

    #[test]
    fn test_retell_conversation_property_keeps_the_newest_that_fit(
        lengths in vec(1_usize..30_000, 1..8),
    ) {
        let mut chat = Vec::new();
        for (number, length) in lengths.iter().enumerate() {
            let text = format!("message-{number}-{}", "x".repeat(*length));
            chat.push(chat_message_by(ChatAuthor::Agent, &text));
        }

        let retold = retell_conversation(&chat, 0).unwrap_or_default();

        let newest = format!("message-{}-", chat.len() - 1);
        prop_assert!(retold.len() < LONGEST_PROMPT);
        prop_assert!(retold.contains(&newest));
    }

    #[test]
    fn test_retell_conversation_property_a_huge_message_keeps_its_start(
        letter in select(vec!['x', 'é', '中', '🎉']),
        opening in "[a-z]{1,12}",
        huge_length in LONGEST_RETOLD..LONGEST_RETOLD * 3,
        later_lengths in vec(1_usize..9_000, 0..4),
    ) {
        let huge = format!("{opening}{}", letter.to_string().repeat(huge_length));
        let mut chat = vec![chat_message_by(ChatAuthor::You, &huge)];
        for (number, length) in later_lengths.iter().enumerate() {
            let text = format!("later-{number}-{}", "y".repeat(*length));
            chat.push(chat_message_by(ChatAuthor::Agent, &text));
        }

        let retold = retell_conversation(&chat, 1).unwrap_or_default();

        let kept_start = format!("{opening}{letter}");
        let told_letters = retold.matches(letter).count();
        let later_length: usize = later_lengths.iter().sum();
        let told_length = told_letters * letter.len_utf8() + later_length;
        prop_assert!(retold.contains(&kept_start));
        prop_assert!(retold.contains(LEFT_OUT_WORDS));
        prop_assert!(retold.len() < LONGEST_PROMPT);
        prop_assert!(told_length > LONGEST_RETOLD - 200);
        for number in 0..later_lengths.len() {
            let later = format!("later-{number}-");
            prop_assert!(retold.contains(&later));
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EXECUTION_CASES))]

    #[test]
    fn test_answer_user_messages_property_a_lost_session_starts_again(
        title in "[a-z]{4,12}",
        earlier in "earlier-[a-z]{4,12}",
        newest in "newest-[a-z]{4,12}",
        policy in any_policy(),
    ) {
        let restarted = write_after_loss(&title, &earlier, &newest, policy)
            .map_err(to_case_error)?;

        let expected_calls = [
            format!("{newest} {LOST_SESSION}"),
            format!("{title} none"),
        ];
        prop_assert_eq!(restarted.outcome, RunOutcome::Finished);
        prop_assert_eq!(restarted.calls, expected_calls);
        prop_assert!(restarted.prompt.contains(&earlier));
        prop_assert!(restarted.prompt.ends_with(&newest));
        prop_assert!(restarted.failures.is_empty());
        prop_assert_eq!(restarted.replies, [format!("finished {title}")]);
    }

    #[test]
    fn test_answer_user_messages_property_a_started_session_is_not_retold(
        name in "[a-z]{4,12}",
        earlier in "earlier-[a-z]{4,12}",
        policy in any_policy(),
    ) {
        let mut scenario = ClaudeScenario::in_project(&name, policy)
            .map_err(to_case_error)?;
        let run = &mut scenario.assignment.run;
        run.agent_session = Some(KNOWN_SESSION.to_owned());
        run.chat = vec![chat_message_by(ChatAuthor::You, &earlier)];
        scenario.assignment.follow_up = follow_up_with(Some(1));
        let newest = format!("{name}\nplease-break-midway");
        let server = FakeServer::with_queue(Vec::new())
            .with_user_messages(&[&earlier, &newest]);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        let calls = read_calls(&scenario.folders).map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(calls, [format!("{name} {KNOWN_SESSION}")]);
        prop_assert_eq!(
            failure_reasons(&run.events),
            ["the agent exited with code 3"]
        );
    }
}
