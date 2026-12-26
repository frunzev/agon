use orchestration_node::commands::command_names;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::agon_desk::{AgonDesk, open_desk_or_panic};
use crate::support::command_builders::PreparedWorkspace;
use crate::support::test_device::{fail, read_text};

const FIRST_MESSAGE: &str = "fix the login bug in api";
const FIRST_MESSAGE_CASES: u32 = 2;
const COMMANDS_ONLY_THE_APP_KNOWS: [&str; 3] =
    ["delete_job", "search_tasks", "group_tasks_by_project"];
const COMMAND_LINE_PREFIX: &str = "- ";
const FORBIDDEN_COMMANDS: [&str; 7] = [
    "approve_pairing",
    "revoke_device",
    "sign_workflow",
    "set_protected_files",
    "add_device_to_workspace",
    "save_agent_api_key",
    "answer_person_step",
];

fn start_command(prepared: &PreparedWorkspace, message: &str) -> Value {
    json!({
        "command": "start_agon_chat",
        "workspace_id": prepared.workspace_id,
        "message": message,
    })
}

fn find_chat(desk: &AgonDesk) -> Result<Value, String> {
    desk.prepared.device.run(&json!({
        "command": "find_agon_chat",
        "workspace_id": desk.prepared.workspace_id,
    }))
}

fn start_chat_or_panic(desk: &AgonDesk, message: &str) -> Value {
    let command = start_command(&desk.prepared, message);
    match desk.prepared.device.run(&command) {
        Ok(chat) => chat,
        Err(problem) => panic!("the chat with Agon starts: {problem}"),
    }
}

fn read_agon_instructions(desk: &AgonDesk) -> String {
    match desk.claim_chat() {
        Ok(assignment) => assignment.task.details,
        Err(problem) => panic!("a runner claims the chat: {problem}"),
    }
}

#[test]
fn a_workspace_without_a_chat_finds_none() {
    let desk = open_desk_or_panic();

    assert_eq!(find_chat(&desk), Ok(Value::Null));
}

#[test]
fn a_started_chat_is_found_with_its_first_message() {
    let desk = open_desk_or_panic();

    let started = start_chat_or_panic(&desk, FIRST_MESSAGE);

    assert_eq!(started["first_message"], FIRST_MESSAGE);
    assert_eq!(find_chat(&desk), Ok(started));
}

#[test]
fn a_newer_chat_replaces_the_earlier_one() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);

    let newer = start_chat_or_panic(&desk, "make a skill");

    assert_eq!(find_chat(&desk), Ok(newer));
}

#[test]
fn an_empty_first_message_is_refused() {
    let desk = open_desk_or_panic();

    let refused = desk
        .prepared
        .device
        .run(&start_command(&desk.prepared, " \n"));

    assert_eq!(refused, Err("the message cannot be empty".to_owned()));
}

#[test]
fn the_chat_with_agon_is_not_listed_as_a_task() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);

    let listed = desk.prepared.device.run(&json!({
        "command": "list_tasks",
        "workspace_id": desk.prepared.workspace_id,
    }));

    let Ok(listed) = listed else {
        panic!("the tasks are listed: {listed:?}");
    };
    assert_eq!(listed["tasks"], json!([]));
}

#[test]
fn agon_is_told_only_commands_the_app_knows() {
    let desk = open_desk_or_panic();
    start_chat_or_panic(&desk, FIRST_MESSAGE);

    let instructions = read_agon_instructions(&desk);

    let mut known_names = command_names();
    known_names.extend(COMMANDS_ONLY_THE_APP_KNOWS);
    let mut told_names = Vec::new();
    for line in instructions.lines() {
        let Some(command_line) = line.strip_prefix(COMMAND_LINE_PREFIX) else {
            continue;
        };
        let name = command_line.split(' ').next().unwrap_or_default();
        assert!(known_names.contains(&name), "unknown command {name}");
        told_names.push(name.to_owned());
    }
    assert!(told_names.contains(&"create_task".to_owned()));
    for forbidden in FORBIDDEN_COMMANDS {
        assert!(!told_names.contains(&forbidden.to_owned()), "{forbidden}");
    }
}

#[test]
fn test_start_agon_chat_property_any_first_message_is_kept() {
    let desk = open_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(FIRST_MESSAGE_CASES));

    let outcome = runner.run(&"\\PC{0,80}[a-z]\\PC{0,80}", |message| {
        let command = start_command(&desk.prepared, &message);
        let started = desk.prepared.device.run(&command).map_err(fail)?;
        let found = find_chat(&desk).map_err(fail)?;

        let kept = read_text(&found, "/first_message").map_err(fail)?;
        prop_assert_eq!(kept, message);
        prop_assert_eq!(&found["run_id"], &started["run_id"]);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
