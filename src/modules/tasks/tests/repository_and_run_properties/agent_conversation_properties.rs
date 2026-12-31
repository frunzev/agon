use agon_modules::tasks::{
    AgentQuestion, ChatAuthor, ChatMessage, Run, RunProblem, StepStatus,
    answer_question, ask_question, list_slash_commands, mark_messages_read,
};
use chrono::{DateTime, Utc};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use crate::repository_and_run_properties::step_status_support::{
    pair_bystander_steps, unfinished_run, with_chosen_step,
};
use crate::support::business_rules::entity_strategies::ordinary_timestamp;

fn agent_question() -> impl Strategy<Value = AgentQuestion> {
    (
        any::<String>(),
        vec(any::<String>(), 0..4),
        ordinary_timestamp(),
    )
        .prop_map(|(text, choices, asked_at)| AgentQuestion {
            text,
            choices,
            asked_at,
        })
}

fn chat_message() -> impl Strategy<Value = ChatMessage> {
    let author =
        select(vec![ChatAuthor::You, ChatAuthor::Agent, ChatAuthor::Tool]);
    let read_at = option::of(ordinary_timestamp());
    (author, any::<String>(), ordinary_timestamp(), read_at).prop_map(
        |(author, text, at, read_at)| ChatMessage {
            at,
            author,
            text,
            is_error: false,
            waiting_to_send: false,
            choice: None,
            read_at,
            proof: None,
        },
    )
}

fn succeed(changed: Result<Run, RunProblem>) -> Result<Run, TestCaseError> {
    changed.map_err(|problem| TestCaseError::fail(problem.to_string()))
}

fn read_question(run: &Run, step_name: &str) -> Option<AgentQuestion> {
    let step = run.steps.iter().find(|step| step.name == step_name)?;
    step.question.clone()
}

fn read_status(run: &Run, step_name: &str) -> Option<StepStatus> {
    let step = run.steps.iter().find(|step| step.name == step_name)?;
    Some(step.status)
}

fn forget_reading(chat: &[ChatMessage]) -> Vec<ChatMessage> {
    let mut unread_chat = Vec::new();
    for message in chat {
        unread_chat.push(ChatMessage {
            read_at: None,
            ..message.clone()
        });
    }
    unread_chat
}

fn read_times(chat: &[ChatMessage]) -> Vec<Option<DateTime<Utc>>> {
    chat.iter().map(|message| message.read_at).collect()
}

proptest! {
    #[test]
    fn test_ask_question_property_only_the_asking_step_waits(
        (run, step_name) in with_chosen_step(unfinished_run()),
        question in agent_question(),
        at in ordinary_timestamp(),
    ) {
        let asking = succeed(ask_question(&run, &step_name, &question, at))?;

        let status = read_status(&asking, &step_name);
        prop_assert_eq!(status, Some(StepStatus::WaitingForPerson));
        prop_assert_eq!(read_question(&asking, &step_name), Some(question));
        for (before, after) in pair_bystander_steps(&run, &asking, &step_name)
        {
            prop_assert_eq!(before, after);
        }
        prop_assert_eq!(asking.chat, run.chat);
    }

    #[test]
    fn test_answer_question_property_the_answer_ends_the_question(
        (run, step_name) in with_chosen_step(unfinished_run()),
        question in agent_question(),
        answer in any::<String>(),
        at in ordinary_timestamp(),
    ) {
        let asking = succeed(ask_question(&run, &step_name, &question, at))?;

        let answered =
            succeed(answer_question(&asking, &step_name, &answer, None, at))?;

        prop_assert_eq!(read_question(&answered, &step_name), None);
        let status = read_status(&answered, &step_name);
        prop_assert_eq!(status, Some(StepStatus::Running));
        let (added, earlier) = answered
            .chat
            .split_last()
            .ok_or_else(|| TestCaseError::fail("the answer was lost"))?;
        prop_assert_eq!(earlier, asking.chat.as_slice());
        prop_assert_eq!(&added.text, &answer);
        prop_assert_eq!(added.author, ChatAuthor::You);
        prop_assert_eq!(added.at, at);
        prop_assert_eq!(added.read_at, None);
    }

    #[test]
    fn test_answer_question_property_unknown_steps_are_refused(
        run in unfinished_run(),
        question in agent_question(),
        answer in any::<String>(),
        at in ordinary_timestamp(),
    ) {
        let step_name: String =
            run.steps.iter().map(|step| step.name.as_str()).collect();
        let step_name = format!("{step_name} missing");
        let refusal = Err(RunProblem::UnknownStep {
            step_name: step_name.clone(),
        });

        let asked = ask_question(&run, &step_name, &question, at);
        let answered =
            answer_question(&run, &step_name, &answer, None, at);

        prop_assert_eq!(asked, refusal.clone());
        prop_assert_eq!(answered, refusal);
    }

    #[test]
    fn test_mark_messages_read_property_only_the_first_user_messages(
        chat in vec(chat_message(), 0..12),
        read_count in 0_usize..14,
        at in ordinary_timestamp(),
    ) {
        let unread_chat = forget_reading(&chat);

        let mut marked = unread_chat.clone();
        mark_messages_read(&mut marked, read_count, at);

        prop_assert_eq!(forget_reading(&marked), unread_chat);
        let mut expected_user_times = Vec::new();
        let mut user_times = Vec::new();
        for message in &marked {
            if message.author == ChatAuthor::You {
                let is_read = expected_user_times.len() < read_count;
                expected_user_times.push(is_read.then_some(at));
                user_times.push(message.read_at);
            } else {
                prop_assert_eq!(message.read_at, None);
            }
        }
        prop_assert_eq!(user_times, expected_user_times);
    }

    #[test]
    fn test_mark_messages_read_property_earlier_read_times_stay(
        chat in vec(chat_message(), 0..12),
        read_count in 0_usize..14,
        at in ordinary_timestamp(),
        later_at in ordinary_timestamp(),
    ) {
        let mut marked = chat.clone();
        mark_messages_read(&mut marked, read_count, at);

        let read_time_pairs =
            read_times(&chat).into_iter().zip(read_times(&marked));
        for (before, after) in read_time_pairs {
            prop_assert!(before.is_none() || before == after);
        }
        let mut marked_again = marked.clone();
        mark_messages_read(&mut marked_again, read_count, later_at);
        prop_assert_eq!(marked_again, marked);
    }

    #[test]
    fn test_list_slash_commands_property_only_the_named_step_lists_them(
        (run, step_name) in with_chosen_step(unfinished_run()),
        commands in vec("/[a-z]{1,8}", 0..5),
    ) {
        let listed = list_slash_commands(&run, &step_name, &commands);

        for (before, after) in run.steps.iter().zip(&listed.steps) {
            if before.name == step_name {
                prop_assert_eq!(&after.slash_commands, &commands);
            } else {
                prop_assert_eq!(before, after);
            }
        }
        let restored = Run {
            steps: run.steps.clone(),
            ..listed
        };
        prop_assert_eq!(restored, run);
    }
}
