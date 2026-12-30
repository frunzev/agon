use agon_modules::tasks::{
    AgentQuestion, ChatAuthor, OpenPersonStep, Run, RunEvent, RunStatus,
    StepStatus,
};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::approve_request::server::finished_run_properties::finished_run_support::list_open_steps;
use crate::support::server_properties::branching_fixtures::{
    answer_step, read_run,
};
use crate::support::server_properties::deletion_fixtures::read_last_audit_event;
use crate::support::server_properties::follow_up_fixtures::{
    change_step_status, send_person_message,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, post_events, start_claimed_run,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const QUESTION_CASES: u32 = 6;
const MOST_CHOICES: usize = 4;
const MOST_MESSAGES: usize = 4;
const MOST_COMMANDS: usize = 5;
const QUESTION_PATTERN: &str = "[a-z][a-z ]{0,30}";
const WORD_PATTERN: &str = "[a-z]{1,12}";

async fn post_as_holder(
    test: &TestServer,
    claimed: &ClaimedRun,
    event: RunEvent,
) -> Run {
    let events = vec![event];
    let (status, run) =
        post_events(test, &claimed.holder, &claimed.run, events).await;
    assert_eq!(status, StatusCode::OK);
    run.expect("the changed run is answered")
}

async fn ask_as_agent(
    test: &TestServer,
    question: &AgentQuestion,
) -> ClaimedRun {
    let claimed = start_claimed_run(test).await;
    change_step_status(test, &claimed, StepStatus::Running).await;
    let event = RunEvent::QuestionAsked {
        step_name: claimed.run.steps[0].name.clone(),
        question: question.clone(),
    };
    let asking_run = post_as_holder(test, &claimed, event).await;
    ClaimedRun {
        run: asking_run,
        ..claimed
    }
}

async fn answer_as_owner(
    test: &TestServer,
    claimed: &ClaimedRun,
    answer: &str,
) -> TestResponse {
    let owner = &claimed.account.owner;
    let step_name = &claimed.run.steps[0].name;
    answer_step(test, owner, &claimed.run, step_name, answer).await
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(QUESTION_CASES))]

    #[test]
    fn test_list_agent_questions_property_shows_the_question_as_asked(
        text in QUESTION_PATTERN,
        choices in vec(WORD_PATTERN, 0..MOST_CHOICES),
    ) {
        let test = TestServer::start();
        let asked_at = test.now();
        let question = AgentQuestion { text, choices, asked_at };

        let (claimed, open_steps, audit_event) = block_on(async {
            let claimed = ask_as_agent(&test, &question).await;
            let owner = &claimed.account.owner;
            let open_steps = list_open_steps(&test, owner).await;
            let audit_event =
                read_last_audit_event(&test, &claimed.account).await;
            (claimed, open_steps, audit_event)
        });

        let step = &claimed.run.steps[0];
        let expected_step = OpenPersonStep {
            run_id: claimed.run.id,
            task_id: claimed.run.task_id,
            workspace_id: claimed.account.workspace_id,
            step_name: step.name.clone(),
            question: question.text.clone(),
            choices: question.choices.clone(),
            asked_at: Some(asked_at),
            is_agent_question: true,
        };
        let event_start = format!("Asked a person in step {} in ", step.name);
        prop_assert_eq!(step.status, StepStatus::WaitingForPerson);
        prop_assert_eq!(step.question.as_ref(), Some(&question));
        prop_assert_eq!(open_steps, vec![expected_step]);
        prop_assert!(audit_event.starts_with(&event_start));
    }

    #[test]
    fn test_record_person_answer_property_an_answer_resumes_the_agent(
        text in QUESTION_PATTERN,
        choices in vec(WORD_PATTERN, 0..MOST_CHOICES),
        answer in WORD_PATTERN,
    ) {
        let test = TestServer::start();
        let asked_at = test.now();
        let question = AgentQuestion { text, choices, asked_at };

        let (first, second, open_steps, stored_run) = block_on(async {
            let claimed = ask_as_agent(&test, &question).await;
            let first = answer_as_owner(&test, &claimed, &answer).await;
            let second = answer_as_owner(&test, &claimed, &answer).await;
            let owner = &claimed.account.owner;
            let open_steps = list_open_steps(&test, owner).await;
            let stored_run =
                read_run(&test, &claimed.account, &claimed.run).await;
            (first, second, open_steps, stored_run)
        });

        prop_assert_eq!(first.status, StatusCode::OK);
        prop_assert_eq!(second.status, StatusCode::CONFLICT);
        prop_assert!(open_steps.is_empty());
        let answered_run: Run = first.json();
        prop_assert_eq!(&stored_run, &answered_run);
        prop_assert_eq!(answered_run.status, RunStatus::Running);
        let step = &answered_run.steps[0];
        prop_assert_eq!(step.status, StepStatus::Running);
        prop_assert_eq!(&step.question, &None);
        prop_assert_eq!(answered_run.chat.len(), 1);
        prop_assert_eq!(answered_run.chat[0].author, ChatAuthor::You);
        prop_assert_eq!(&answered_run.chat[0].text, &answer);
    }

    #[test]
    fn test_apply_run_event_property_reading_marks_the_first_messages(
        message_count in 0..=MOST_MESSAGES,
        read_count in 0..=MOST_MESSAGES,
    ) {
        let test = TestServer::start();
        let marked_run = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let owner = &claimed.account.owner;
            for position in 0..message_count {
                send_person_message(&test, owner, &claimed.run, position)
                    .await;
            }
            let event = RunEvent::MessagesRead {
                count: read_count,
                step_name: None,
            };
            post_as_holder(&test, &claimed, event).await
        });

        prop_assert_eq!(marked_run.chat.len(), message_count);
        for (position, message) in marked_run.chat.iter().enumerate() {
            let expected = (position < read_count).then_some(test.now());
            prop_assert_eq!(message.read_at, expected);
        }
    }

    #[test]
    fn test_apply_run_event_property_the_newest_command_list_is_kept(
        earlier_commands in vec(WORD_PATTERN, 0..MOST_COMMANDS),
        newest_commands in vec(WORD_PATTERN, 0..MOST_COMMANDS),
    ) {
        let test = TestServer::start();
        let stored_run = block_on(async {
            let claimed = start_claimed_run(&test).await;
            for commands in [&earlier_commands, &newest_commands] {
                let event = RunEvent::SlashCommandsListed {
                    step_name: claimed.run.steps[0].name.clone(),
                    commands: commands.clone(),
                };
                post_as_holder(&test, &claimed, event).await;
            }
            read_run(&test, &claimed.account, &claimed.run).await
        });

        prop_assert_eq!(&stored_run.steps[0].slash_commands, &newest_commands);
    }
}
