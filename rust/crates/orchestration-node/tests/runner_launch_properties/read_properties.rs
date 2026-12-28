use orchestration_api::work::RunAssignment;
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_node::runner_bridge::NodeRunnerServer;
use orchestration_runner::runner_server::RunnerServer;
use proptest::prelude::*;
use serde_json::json;

use crate::runner_launch_properties::claimed_desk::{
    ClaimedDesk, open_claimed_desk, open_desk_with_runner,
};
use crate::runner_launch_properties::server_desk::{
    DETAILS_PATTERN, NO_ACCOUNT, SERVER_CASES, ServerDesk, chat_event,
    open_accountless_runner, server_desk, unknown_step,
};
use crate::support::test_device::{describe, fail};

const MOST_MESSAGES: usize = 4;
const CHAT_PATTERN: &str = "[A-Za-z0-9]{1,12}( [A-Za-z0-9]{1,12}){0,2}";
const UNICODE_PATTERN: &str = "[a-z]{1,4}[\u{e9}\u{4e16}\u{1f600} ]{0,6}[a-z]";

fn read_messages(
    desk: &ServerDesk,
    runner: &NodeRunnerServer,
    assignment: &RunAssignment,
) -> Result<Vec<ChatMessage>, String> {
    let step = assignment.step_in_work();
    let messages = desk.wait(runner.read_user_messages(&step));
    let held_messages = messages.map_err(describe)?;
    held_messages.ok_or_else(|| "the step was taken back".to_owned())
}

fn texts_of(messages: &[ChatMessage]) -> Vec<String> {
    let mut texts = Vec::new();
    for message in messages {
        texts.push(message.text.clone());
    }
    texts
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SERVER_CASES))]

    #[test]
    fn test_read_user_messages_property_skips_what_the_agent_said(
        person_texts in prop::collection::vec(CHAT_PATTERN, 1..MOST_MESSAGES),
        agent_texts in prop::collection::vec(CHAT_PATTERN, 1..MOST_MESSAGES),
    ) {
        let ClaimedDesk { desk, runner, assignment } =
            open_claimed_desk("person chat").map_err(fail)?;
        let run_id = assignment.run.id;
        for (person_text, agent_text) in person_texts.iter().zip(&agent_texts)
        {
            desk.send_chat(run_id, person_text).map_err(fail)?;
            let event = chat_event(ChatAuthor::Agent, agent_text);
            desk.post(&runner, run_id, vec![event]).map_err(fail)?;
        }

        let messages =
            read_messages(desk, &runner, &assignment).map_err(fail)?;

        let pairs = person_texts.len().min(agent_texts.len());
        prop_assert_eq!(texts_of(&messages), person_texts[..pairs].to_vec());
        for message in &messages {
            prop_assert_eq!(message.author, ChatAuthor::You);
        }
    }

    #[test]
    fn test_read_user_messages_property_an_unknown_run_is_refused(
        number in any::<u128>(),
    ) {
        let (desk, runner) = open_desk_with_runner().map_err(fail)?;

        let step = unknown_step(number);
        let messages = desk.wait(runner.read_user_messages(&step));

        prop_assert!(messages.is_err(), "{:?}", messages);
    }

    #[test]
    fn test_read_user_messages_property_a_quiet_run_has_none(
        details in DETAILS_PATTERN,
        agent_texts in prop::collection::vec(CHAT_PATTERN, 0..MOST_MESSAGES),
    ) {
        let ClaimedDesk { desk, runner, assignment } =
            open_claimed_desk(&details).map_err(fail)?;
        for agent_text in &agent_texts {
            let event = chat_event(ChatAuthor::Agent, agent_text);
            desk.post(&runner, assignment.run.id, vec![event])
                .map_err(fail)?;
        }

        let messages =
            read_messages(desk, &runner, &assignment).map_err(fail)?;

        prop_assert_eq!(messages, Vec::new());
    }

    #[test]
    fn test_read_held_messages_property_opens_every_text_exactly(
        text in UNICODE_PATTERN,
    ) {
        let ClaimedDesk { desk, runner, assignment } =
            open_claimed_desk("unicode chat").map_err(fail)?;

        desk.send_chat(assignment.run.id, &text).map_err(fail)?;
        let messages =
            read_messages(desk, &runner, &assignment).map_err(fail)?;

        prop_assert_eq!(texts_of(&messages), vec![text]);
    }

    #[test]
    fn test_read_held_messages_property_keeps_the_sending_order(
        texts in prop::collection::vec(CHAT_PATTERN, 1..MOST_MESSAGES),
    ) {
        let ClaimedDesk { desk, runner, assignment } =
            open_claimed_desk("ordered chat").map_err(fail)?;
        for text in &texts {
            desk.send_chat(assignment.run.id, text).map_err(fail)?;
        }

        let messages =
            read_messages(desk, &runner, &assignment).map_err(fail)?;

        prop_assert_eq!(texts_of(&messages), texts);
    }

    #[test]
    fn test_read_held_messages_property_needs_an_account(
        number in any::<u128>(),
    ) {
        let (_device, runner) = open_accountless_runner().map_err(fail)?;
        let desk = server_desk().map_err(fail)?;

        let step = unknown_step(number);
        let messages = desk.wait(runner.read_user_messages(&step));

        let reason = messages.map_err(|problem| problem.reason);
        prop_assert_eq!(reason, Err(NO_ACCOUNT.to_owned()));
    }

    #[test]
    fn test_is_step_taken_back_property_a_claimed_step_stays(
        details in DETAILS_PATTERN,
        repeat_count in 1_usize..3,
    ) {
        let ClaimedDesk { desk, runner, assignment } =
            open_claimed_desk(&details).map_err(fail)?;
        let step = assignment.step_in_work();

        for _ in 0..repeat_count {
            let taken_back = desk.wait(runner.is_step_taken_back(&step));
            prop_assert_eq!(taken_back, Ok(false));
        }
    }

    #[test]
    fn test_is_step_taken_back_property_a_cancelled_run_takes_it_back(
        details in DETAILS_PATTERN,
    ) {
        let ClaimedDesk { desk, runner, assignment } =
            open_claimed_desk(&details).map_err(fail)?;

        desk.device()
            .run(&json!({
                "command": "cancel_run",
                "run_id": assignment.run.id.0.to_string(),
            }))
            .map_err(fail)?;
        let step = assignment.step_in_work();
        let taken_back = desk.wait(runner.is_step_taken_back(&step));

        prop_assert_eq!(taken_back, Ok(true));
    }

    #[test]
    fn test_is_step_taken_back_property_an_unknown_run_is_refused(
        number in any::<u128>(),
    ) {
        let (desk, runner) = open_desk_with_runner().map_err(fail)?;

        let step = unknown_step(number);
        let taken_back = desk.wait(runner.is_step_taken_back(&step));

        prop_assert!(taken_back.is_err(), "{:?}", taken_back);
    }
}
