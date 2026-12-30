use std::fs;
use std::path::Path;

use agon_modules::tasks::{AttachedFile, read_attached_file};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::requirements::fleet_text::{
    CHAT_OF_RUN, LOG_OF_RUN, contains_text, list_texts_in,
};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_file_steps::attach_file_to;
use crate::support::requirements::task_window_world::TaskWindowWorld;
use crate::support::waiting::wait_for;

const CLIENT_ROLE: &str = "client";
const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
const PICTURE_SIDE: u32 = 64;
const PICTURE_MARK: &str = "made-up login page";
const BEFORE_TEXT: &str = "I open the login page";
const AFTER_TEXT: &str = "The login page is fine";
const MESSAGE_TEXT: &str = "look at this";
const NO_OPENED_CHAT: &str = "no chat was opened";
const STORED_FILES_FOLDER: &str = "attached-files";

fn compose_made_up_picture() -> Vec<u8> {
    let mut picture = PNG_START.to_vec();
    picture.extend_from_slice(&PICTURE_SIDE.to_be_bytes());
    picture.extend_from_slice(&PICTURE_SIDE.to_be_bytes());
    picture.extend_from_slice(PICTURE_MARK.as_bytes());
    picture
}

fn compose_picture_answer(picture: &[u8]) -> String {
    let source = json!({
        "type": "base64",
        "media_type": "image/png",
        "data": STANDARD.encode(picture),
    });
    let answer = json!({
        "type": "tool_result",
        "tool_use_id": "made-up-call",
        "content": [{ "type": "image", "source": source }],
    });
    json!({ "type": "user", "message": { "content": [answer] } }).to_string()
}

fn find_file_in(text: &str) -> Option<AttachedFile> {
    text.lines().find_map(read_attached_file)
}

fn describe_picture_reading(workspace_id: &str, file: &AttachedFile) -> Value {
    json!({
        "command": "read_attached_picture",
        "workspace_id": workspace_id,
        "file_id": file.id,
    })
}

fn check_is_made_up_picture(preview: &Value) -> Result<(), String> {
    let expected = STANDARD.encode(compose_made_up_picture());
    if preview["base64_content"] == expected.as_str() {
        return Ok(());
    }
    Err(format!("the picture is read as {preview}"))
}

pub fn find_file_in_chat(
    run: &Value,
    file_name: &str,
) -> Result<AttachedFile, String> {
    let texts = list_texts_in(run, CHAT_OF_RUN);
    let mut files = texts.iter().filter_map(|text| find_file_in(text));
    files
        .find(|file| file.name == file_name)
        .ok_or_else(|| format!("{file_name} is not in {texts:?}"))
}

fn take_screenshot(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let answer = compose_picture_answer(&compose_made_up_picture());
    let agents = &mut world.agents;
    agents.order(&title, &json!({ "order": "say", "text": BEFORE_TEXT }))?;
    agents.wait_for_agent_text(&title, BEFORE_TEXT)?;
    agents.order(&title, &json!({ "order": "print_line", "line": answer }))?;
    agents.order(&title, &json!({ "order": "say", "text": AFTER_TEXT }))?;
    agents.wait_for_agent_text(&title, AFTER_TEXT)
}

fn check_chat_holds_screenshot(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = world.agents.read_run(&captured(captures, 0)?)?;
    let texts = list_texts_in(&run, LOG_OF_RUN);
    let file = texts
        .iter()
        .find_map(|text| find_file_in(text))
        .ok_or_else(|| format!("no picture is in {texts:?}"))?;
    let fleet = world.agents.fleet()?;
    let reading = describe_picture_reading(&fleet.workspace_id, &file);
    check_is_made_up_picture(&fleet.run(&reading)?)
}

fn check_place_of_screenshot(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = world.agents.read_run(&world.last_title()?)?;
    for part in [LOG_OF_RUN, CHAT_OF_RUN] {
        let texts = list_texts_in(&run, part);
        let before = texts.iter().position(|text| text.contains(BEFORE_TEXT));
        let picture =
            texts.iter().position(|text| find_file_in(text).is_some());
        let after = texts.iter().position(|text| text.contains(AFTER_TEXT));
        let is_in_place =
            before.is_some() && before < picture && picture < after;
        if !is_in_place {
            return Err(format!("the chat is in the order {texts:?}"));
        }
    }
    Ok(())
}

fn send_picture(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let file_name = captured(captures, 1)?;
    world.start_working_agent(&title)?;
    let picture = compose_made_up_picture();
    let fleet = world.agents.fleet()?;
    let message = attach_file_to(fleet, MESSAGE_TEXT, &file_name, &picture)?;
    world.agents.send_message(&title, &message)?;

    let run = world.agents.read_run(&title)?;
    let file = find_file_in_chat(&run, &file_name)?;
    let fleet = world.agents.fleet()?;
    let reading = describe_picture_reading(&fleet.workspace_id, &file);
    check_is_made_up_picture(&fleet.run(&reading)?)
}

fn open_chat_on_client(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let run_id = world.agents.run_id(&world.last_title()?)?;
    let fleet = world.agents.fleet()?;
    fleet.pair_machine(&client_name, CLIENT_ROLE)?;
    let opening = json!({ "command": "show_run", "run_id": run_id });
    let opened_chat = wait_for(CLAIM_LIMIT, "the chat to open", || {
        Ok(fleet.run_on_machine(&client_name, &opening).ok())
    })?;
    world.opened_chat = Some(opened_chat["run"].clone());
    Ok(())
}

fn check_client_shows_picture(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let run = world.opened_chat.clone().ok_or(NO_OPENED_CHAT)?;
    let file = find_file_in_chat(&run, &captured(captures, 1)?)?;
    let fleet = world.agents.fleet()?;
    let reading = describe_picture_reading(&fleet.workspace_id, &file);
    check_is_made_up_picture(&fleet.run_on_machine(&client_name, &reading)?)
}

fn check_files_hide(
    folder: &Path,
    hidden_texts: &[&str],
) -> Result<(), String> {
    for entry in fs::read_dir(folder).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        if path.is_dir() {
            check_files_hide(&path, hidden_texts)?;
            continue;
        }
        let contents = fs::read(&path).map_err(describe)?;
        for text in hidden_texts {
            if contains_text(&contents, text) {
                return Err(format!("the app server can read {text}"));
            }
        }
    }
    Ok(())
}

fn check_server_holds_ciphertext(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let file_name = captured(captures, 0)?;
    let run = world.opened_chat.clone().ok_or(NO_OPENED_CHAT)?;
    let file = find_file_in_chat(&run, &file_name)?;
    let fleet = world.agents.fleet()?;
    let data_folder = fleet.server.data_folder();
    let stored_file = data_folder
        .join(STORED_FILES_FOLDER)
        .join(&fleet.workspace_id)
        .join(file.id.0.to_string());
    if !stored_file.is_file() {
        return Err(format!("the app server does not hold {file_name}"));
    }
    check_files_hide(data_folder, &[&file_name, PICTURE_MARK])
}

pub const TASK_WINDOW_PICTURE_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the agent takes a screenshot of the login page",
        handler: take_screenshot,
    },
    StepDefinition {
        pattern: "the chat of {string} holds that screenshot",
        handler: check_chat_holds_screenshot,
    },
    StepDefinition {
        pattern: "it is at the place in the chat where the agent took it",
        handler: check_place_of_screenshot,
    },
    StepDefinition {
        pattern: "the chat of {string} shows the picture {string}",
        handler: send_picture,
    },
    StepDefinition {
        pattern: "the user opens the chat on the paired client {string}",
        handler: open_chat_on_client,
    },
    StepDefinition {
        pattern: "{string} shows the picture {string}",
        handler: check_client_shows_picture,
    },
    StepDefinition {
        pattern: "the app server holds {string} only as ciphertext",
        handler: check_server_holds_ciphertext,
    },
];
