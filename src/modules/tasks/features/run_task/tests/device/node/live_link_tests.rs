use std::fs;
use std::time::Duration;

use agon_modules::devices::EndpointSecret;
use serde_json::{Value, json};

use crate::support::command_builders::create_task_command;
use crate::support::error_description::describe;
use crate::support::link_attempt::is_link_answered;
use crate::support::node_runtime_properties::watch_desk::LOCAL_NETWORK_LINK;
use crate::support::runner_address::wait_for_runner_address;
use crate::support::task_runs::{
    READ_ONLY_ACCESS, create_local_project, start_created_task,
};
use crate::support::two_nodes::{TwoNodes, start_two_nodes_or_panic};
use crate::support::waiting::wait_for;

const LIVE_LIMIT: Duration = Duration::from_secs(60);
const WATCHED_TASK: &str = "Watch the change";
const FIRST_LIVE_MESSAGE: &str = "first live message";
const FINAL_LIVE_MESSAGE: &str = "final live message";
const USER_MESSAGE: &str = "Please also check the docs";
const AGENT_ANSWER: &str = "answered the follow-up";
const STRANGER_SECRET: [u8; 32] = [77; 32];

fn start_watched_run(nodes: &TwoNodes) -> Result<String, String> {
    let project_id = create_local_project(
        &nodes.client,
        &nodes.workspace_id,
        READ_ONLY_ACCESS,
    )?;
    let mut task =
        create_task_command(&nodes.workspace_id, &project_id, "watch it");
    task["task"]["title"] = json!(WATCHED_TASK);
    let run_id = start_created_task(&nodes.client, &task)?;
    let started_marker = nodes.records.path().join("watch-started");
    wait_for(LIVE_LIMIT, "the watched agent to start", || {
        Ok(started_marker.exists().then_some(()))
    })?;
    Ok(run_id)
}

fn release(nodes: &TwoNodes, marker: &str) -> Result<(), String> {
    fs::write(nodes.records.path().join(marker), "").map_err(describe)
}

fn watch(nodes: &TwoNodes, run_id: &str) -> Result<Value, String> {
    nodes
        .client
        .run(&json!({ "command": "watch_run", "run_id": run_id }))
}

fn show_run(nodes: &TwoNodes, run_id: &str) -> Result<Value, String> {
    nodes
        .client
        .run(&json!({ "command": "show_run", "run_id": run_id }))
}

fn has_chat_text(events: &Value, text: &str) -> bool {
    let Some(events) = events.as_array() else {
        return false;
    };
    events.iter().any(|event| {
        event["kind"] == "chat_appended" && event["message"]["text"] == text
    })
}

fn wait_for_live_message(
    nodes: &TwoNodes,
    run_id: &str,
    text: &str,
) -> Result<Vec<Value>, String> {
    let mut received = Vec::new();
    wait_for(LIVE_LIMIT, "a live message", || {
        let view = watch(nodes, run_id)?;
        let events = view["events"].as_array().cloned().unwrap_or_default();
        received.extend(events);
        let arrived = has_chat_text(&Value::Array(received.clone()), text);
        Ok(arrived.then_some(()))
    })?;
    Ok(received)
}

fn chat_texts(shown: &Value) -> String {
    shown["run"]["chat"].to_string()
}

#[test]
fn a_live_link_streams_events_and_chat_and_falls_back_when_it_drops() {
    let mut nodes = start_two_nodes_or_panic();
    let started = start_watched_run(&nodes);
    let Ok(run_id) = started else {
        panic!("the watched run starts: {started:?}");
    };

    let runner_address = wait_for_runner_address(&nodes);
    let first_view = watch(&nodes, &run_id);
    let Ok(()) = release(&nodes, "release") else {
        panic!("the agent is released");
    };
    let live_events =
        wait_for_live_message(&nodes, &run_id, FIRST_LIVE_MESSAGE);
    let sent = nodes.client.run(&json!({
        "command": "send_chat_message",
        "workspace_id": nodes.workspace_id,
        "run_id": run_id,
        "text": USER_MESSAGE,
    }));
    let reached_history = wait_for(LIVE_LIMIT, "the chat in history", || {
        let shown = show_run(&nodes, &run_id)?;
        Ok(chat_texts(&shown).contains(USER_MESSAGE).then_some(()))
    });
    let restarted = nodes.client.restart();
    let fallback = wait_for(LIVE_LIMIT, "the dropped link", || {
        let shown = show_run(&nodes, &run_id)?;
        let is_lost = shown["link"] == "unreachable"
            && shown["link_lost_at"].is_string();
        Ok(is_lost.then_some(shown))
    });
    let Ok(()) = release(&nodes, "release-2") else {
        panic!("the agent finishes");
    };
    let finished = wait_for(LIVE_LIMIT, "the run to finish", || {
        let shown = show_run(&nodes, &run_id)?;
        let is_done = shown["run"]["status"] == "done";
        Ok(is_done.then_some(shown))
    });

    let Ok(first_view) = first_view else {
        panic!("the run is watched: {first_view:?}");
    };
    let direct_address_count = runner_address.direct_addresses.len();
    assert_ne!(direct_address_count, 0, "{runner_address:?}");
    assert_eq!(first_view["link"], LOCAL_NETWORK_LINK, "{first_view}");
    assert!(live_events.is_ok(), "{live_events:?}");
    assert!(sent.is_ok(), "{sent:?}");
    assert_eq!(reached_history, Ok(()));
    assert_eq!(restarted, Ok(()));
    assert!(fallback.is_ok(), "{fallback:?}");
    let Ok(finished) = finished else {
        panic!("the run finishes: {finished:?}");
    };
    let history = chat_texts(&finished);
    for text in [FIRST_LIVE_MESSAGE, USER_MESSAGE, FINAL_LIVE_MESSAGE] {
        assert!(history.contains(text), "{text} is missing from {history}");
    }
    assert!(history.contains(AGENT_ANSWER), "{history}");
    let resumed = fs::read_to_string(nodes.records.path().join("resumed.txt"));
    assert!(resumed.is_ok_and(|resumed| resumed.contains(USER_MESSAGE)));
}

#[test]
fn a_peer_key_that_belongs_to_no_client_gets_no_answer() {
    let nodes = start_two_nodes_or_panic();
    let address = wait_for_runner_address(&nodes);
    let Ok(client_secret) = nodes.client.load_peer_secret() else {
        panic!("the client keeps its peer secret");
    };
    let stranger_secret = EndpointSecret::new(STRANGER_SECRET);

    let is_stranger_answered = is_link_answered(&stranger_secret, &address);
    let is_client_answered = is_link_answered(&client_secret, &address);

    assert_eq!(is_stranger_answered, Ok(false));
    assert_eq!(is_client_answered, Ok(true));
}
