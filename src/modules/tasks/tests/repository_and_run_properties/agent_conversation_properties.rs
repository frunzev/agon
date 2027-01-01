use agon_modules::tasks::{
    AgentQuestion, AnswerPersonStepRequest, ChatAuthor, ChatMessage, Run,
    RunProblem, StepStatus, answer_question, ask_question, is_message_for,
    list_slash_commands, mark_messages_read,
};
use chrono::{DateTime, Utc};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::{Index, select};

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
            for_step: None,
            read_at,
            proof: None,
        },
    )
}

fn succeed(changed: Result<Run, RunProblem>) -> Result<Run, TestCaseError> {
    changed.map_err(|problem| TestCaseError::fail(problem.to_string()))
}

fn answer_for(step_name: &str, answer: &str) -> AnswerPersonStepRequest {
    AnswerPersonStepRequest {
        answer: answer.to_owned(),
        choice: None,
        for_step: Some(step_name.to_owned()),
        proof: None,
    }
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

fn address_messages(
    run: &Run,
    drawn: &[(ChatMessage, Index)],
) -> Vec<ChatMessage> {
    let mut chat = Vec::new();
    for (message, chosen) in drawn {
        let named_step = run.steps.get(chosen.index(run.steps.len() + 1));
        chat.push(ChatMessage {
            for_step: named_step.map(|step| step.name.clone()),
            ..message.clone()
        });
    }
    chat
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
        let given = answer_for(&step_name, &answer);

        let answered =
            succeed(answer_question(&asking, &step_name, &given, at))?;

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
        prop_assert_eq!(added.for_step.as_ref(), Some(&step_name));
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
        let given = answer_for(&step_name, &answer);

        let asked = ask_question(&run, &step_name, &question, at);
        let answered =
            answer_question(&run, &step_name, &given, at);

        prop_assert_eq!(asked, refusal.clone());
        prop_assert_eq!(answered, refusal);
    }

    #[test]
    fn test_mark_messages_read_property_a_step_reads_only_its_first_messages(
        (run, step_name) in with_chosen_step(unfinished_run()),
        drawn in vec((chat_message(), any::<Index>()), 0..12),
        read_count in 0_usize..14,
        knows_its_step in any::<bool>(),
        at in ordinary_timestamp(),
    ) {
        let run = Run {
            chat: forget_reading(&address_messages(&run, &drawn)),
            ..run
        };
        let reader = knows_its_step.then_some(step_name.as_str());

        let mut marked = run.clone();
        mark_messages_read(&mut marked, reader, read_count, at);

        prop_assert_eq!(forget_reading(&marked.chat), run.chat);
        let mut own_messages = 0;
        for message in &marked.chat {
            let is_own = message.author == ChatAuthor::You
                && reader.is_none_or(|reader| {
                    is_message_for(message, reader, &run.steps)
                });
            own_messages += usize::from(is_own);
            let is_read = is_own && own_messages <= read_count;
            prop_assert_eq!(message.read_at, is_read.then_some(at));
        }
    }

    #[test]
    fn test_mark_messages_read_property_earlier_read_times_stay(
        run in unfinished_run(),
        chat in vec(chat_message(), 0..12),
        read_count in 0_usize..14,
        at in ordinary_timestamp(),
        later_at in ordinary_timestamp(),
    ) {
        let mut marked = Run { chat: chat.clone(), ..run };
        mark_messages_read(&mut marked, None, read_count, at);

        let read_time_pairs =
            read_times(&chat).into_iter().zip(read_times(&marked.chat));
        for (before, after) in read_time_pairs {
            prop_assert!(before.is_none() || before == after);
        }
        let mut marked_again = marked.clone();
        mark_messages_read(&mut marked_again, None, read_count, later_at);
        prop_assert_eq!(marked_again, marked);
    }

    #[test]
    fn test_is_message_for_property_a_named_step_is_the_only_reader(
        run in unfinished_run(),
        message in chat_message(),
        chosen in any::<Index>(),
    ) {
        let named_step = run.steps[chosen.index(run.steps.len())].name.clone();
        let addressed = ChatMessage {
            for_step: Some(named_step.clone()),
            ..message.clone()
        };
        let to_nobody_here = ChatMessage {
            for_step: Some(format!("{named_step} of another run")),
            ..message.clone()
        };

        for step in &run.steps {
            let reads = is_message_for(&addressed, &step.name, &run.steps);
            prop_assert_eq!(reads, step.name == named_step);
            prop_assert!(is_message_for(&message, &step.name, &run.steps));
            prop_assert!(is_message_for(
                &to_nobody_here,
                &step.name,
                &run.steps
            ));
        }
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
