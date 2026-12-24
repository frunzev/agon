use orchestration_core::agent_catalog::AGENT_CATALOG;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::agon_desk::{AgonDesk, open_desk_or_panic};
use crate::support::test_device::{TestDevice, fail, read_text};

const CHOICE_CASES: u32 = 12;
const MESSAGE: &str = "what is running?";

fn list_offered_choices() -> Vec<Value> {
    let mut choices = Vec::new();
    for offer in AGENT_CATALOG {
        for model in offer.models {
            let mut choice =
                json!({ "agent": offer.agent, "model": model.identifier });
            choices.push(choice.clone());
            if let Some(effort) = offer.efforts.last() {
                choice["effort"] = json!(effort.value);
                choices.push(choice);
            }
        }
    }
    choices
}

fn start_chat(desk: &AgonDesk, choice: &Value) -> Result<Value, String> {
    desk.prepared.device.run(&json!({
        "command": "start_agon_chat",
        "workspace_id": desk.prepared.workspace_id,
        "message": MESSAGE,
        "choice": choice,
    }))
}

fn send_message(
    desk: &AgonDesk,
    chat: &Value,
    choice: &Value,
) -> Result<Value, String> {
    desk.prepared.device.run(&json!({
        "command": "send_chat_message",
        "workspace_id": desk.prepared.workspace_id,
        "run_id": chat["run_id"],
        "text": MESSAGE,
        "choice": choice,
    }))
}

fn find_chat(desk: &AgonDesk) -> Result<Value, String> {
    desk.prepared.device.run(&json!({
        "command": "find_agon_chat",
        "workspace_id": desk.prepared.workspace_id,
    }))
}

#[test]
fn test_agent_catalog_property_every_device_reads_the_whole_catalogue() {
    let device = TestDevice::start();
    let Ok(device) = device else {
        panic!("the test device starts: {device:?}");
    };

    let catalogue = device.run(&json!({ "command": "agent_catalog" }));

    assert_eq!(catalogue, Ok(json!({ "agents": AGENT_CATALOG })));
}

#[test]
fn test_start_agon_chat_property_runs_with_any_offered_choice() {
    let desk = open_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(CHOICE_CASES));

    let outcome = runner.run(&select(list_offered_choices()), |choice| {
        let started = start_chat(&desk, &choice).map_err(fail)?;

        prop_assert_eq!(&started["choice"], &choice);
        prop_assert_eq!(
            &started["runs_on"],
            &json!({ "kind": "any_free_runner" })
        );
        prop_assert_eq!(find_chat(&desk), Ok(started));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_send_chat_message_property_changes_only_the_same_agent() {
    let desk = open_desk_or_panic();
    let choices = list_offered_choices();
    let mut runner = TestRunner::new(Config::with_cases(CHOICE_CASES));
    let pairs = (select(choices.clone()), select(choices));

    let outcome = runner.run(&pairs, |(first, next)| {
        let chat = start_chat(&desk, &first).map_err(fail)?;

        let sent = send_message(&desk, &chat, &next);

        let shown = find_chat(&desk).map_err(fail)?;
        let is_same_agent = first["agent"] == next["agent"];
        prop_assert_eq!(sent.is_ok(), is_same_agent, "{:?}", sent);
        let expected = if is_same_agent { next } else { first };
        prop_assert_eq!(&shown["choice"], &expected);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn a_chat_starts_on_the_chosen_runner_with_the_default_agent() {
    let desk = open_desk_or_panic();
    let device = &desk.prepared.device;
    let status = device.run(&json!({ "command": "status" }));
    let device_id = status.and_then(|status| read_text(&status, "/device_id"));
    let Ok(device_id) = device_id else {
        panic!("the device has an id: {device_id:?}");
    };
    let runner = json!({ "kind": "specific_runner", "device_id": device_id });

    let started = device.run(&json!({
        "command": "start_agon_chat",
        "workspace_id": desk.prepared.workspace_id,
        "message": MESSAGE,
        "runs_on": runner,
    }));

    let Ok(started) = started else {
        panic!("the chat starts: {started:?}");
    };
    assert_eq!(started["runs_on"], runner);
    assert_eq!(started["choice"], json!({ "agent": "claude_code" }));
}
