use std::fs;
use std::io::{self, BufRead, Write};
use std::thread;
use std::time::{Duration, Instant};

use agon_modules::devices::{DeviceRole, NodeError, SERVER_UNREACHABLE_KIND};
use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;

use super::saved_join::{SavedJoin, find_saved_join};
use super::setup_arguments::{
    SetupArgumentProblem, SetupArguments, describe_setup_role,
    parse_setup_arguments,
};
use crate::node_runtime::NodeRuntime;

pub const WORDS_PREFIX: &str = "Fingerprint words: ";
const CONFIRMING_ANSWER: &str = "yes";
const JOIN_STATUS_INTERVAL: Duration = Duration::from_millis(500);
const LONGEST_SILENCE: Duration = Duration::from_secs(20);
const WAITING_STATE: &str = "waiting";
const APPROVED_STATE: &str = "approved";
const UNREADABLE_REPLY: &str = "the node answered with unreadable JSON";

#[derive(Debug, Error)]
pub enum MachineSetupProblem {
    #[error(transparent)]
    Arguments(#[from] SetupArgumentProblem),
    #[error("the node configuration cannot be read: {0}")]
    UnreadableConfiguration(io::Error),
    #[error(transparent)]
    NodeStart(#[from] NodeError),
    #[error("{0}")]
    NodeRefusal(String),
    #[error("{0}; run the setup again with the same code to go on")]
    SilentServer(String),
    #[error("the pairing ended as {0}")]
    PairingEnded(String),
    #[error("the words were not confirmed, nothing was paired")]
    WordsNotConfirmed,
    #[error("the terminal cannot be used: {0}")]
    Terminal(#[from] io::Error),
}

#[derive(Debug, Deserialize)]
struct JoinedDevice {
    name: String,
    role: DeviceRole,
}

pub fn set_up_machine(
    arguments: &[String],
    keyboard: &mut impl BufRead,
    terminal: &mut impl Write,
) -> Result<(), MachineSetupProblem> {
    let setup = parse_setup_arguments(arguments)?;
    let configuration = fs::read_to_string(&setup.configuration_path)
        .map_err(MachineSetupProblem::UnreadableConfiguration)?;
    let node_runtime = NodeRuntime::start(&configuration)?;
    let joined = match find_saved_join(&node_runtime, &setup.code)? {
        SavedJoin::Approved(status) => status,
        SavedJoin::WaitsForThisCode => {
            finish_join(&node_runtime, &setup, keyboard, terminal)?
        }
        SavedJoin::NotUsable => {
            run_command(&node_runtime, &describe_join(&setup))?;
            finish_join(&node_runtime, &setup, keyboard, terminal)?
        }
    };
    let device = JoinedDevice::deserialize(&joined["device"])
        .map_err(NodeError::from)?;
    let role_word = describe_setup_role(device.role);
    writeln!(terminal, "{} is paired as {role_word}.", device.name)?;
    Ok(())
}

fn finish_join(
    node_runtime: &NodeRuntime,
    setup: &SetupArguments,
    keyboard: &mut impl BufRead,
    terminal: &mut impl Write,
) -> Result<Value, MachineSetupProblem> {
    let status = wait_for_status(node_runtime, has_words)?;
    if is_approved(&status) {
        return Ok(status);
    }
    let words = read_words(&status);
    show_words(terminal, &words, &setup.device_name)?;
    confirm_words(node_runtime, &words, keyboard)?;
    wait_for_status(node_runtime, is_approved)
}

fn wait_for_status(
    node_runtime: &NodeRuntime,
    is_awaited: fn(&Value) -> bool,
) -> Result<Value, MachineSetupProblem> {
    let mut last_answer = Instant::now();
    loop {
        match ask_join_status(node_runtime) {
            Ok(status) if is_awaited(&status) => return Ok(status),
            Ok(status) => {
                refuse_ended_pairing(&status)?;
                last_answer = Instant::now();
            }
            Err(MachineSetupProblem::SilentServer(_))
                if last_answer.elapsed() < LONGEST_SILENCE => {}
            Err(problem) => return Err(problem),
        }
        thread::sleep(JOIN_STATUS_INTERVAL);
    }
}

fn has_words(status: &Value) -> bool {
    !read_words(status).is_empty()
}

pub(super) fn is_waiting(status: &Value) -> bool {
    status["state"] == WAITING_STATE
}

pub(super) fn is_approved(status: &Value) -> bool {
    status["state"] == APPROVED_STATE
}

fn confirm_words(
    node_runtime: &NodeRuntime,
    words: &[String],
    keyboard: &mut impl BufRead,
) -> Result<(), MachineSetupProblem> {
    let mut answer = String::new();
    keyboard.read_line(&mut answer)?;
    if answer.trim() != CONFIRMING_ANSWER {
        run_command(node_runtime, &json!({ "command": "refuse_join_words" }))?;
        return Err(MachineSetupProblem::WordsNotConfirmed);
    }

    let confirmation = json!({
        "command": "confirm_join_words",
        "fingerprint_words": words,
    });
    run_command(node_runtime, &confirmation)?;
    Ok(())
}

fn refuse_ended_pairing(status: &Value) -> Result<(), MachineSetupProblem> {
    if is_waiting(status) {
        return Ok(());
    }
    let state = status["state"].as_str().unwrap_or_default();
    Err(MachineSetupProblem::PairingEnded(state.to_owned()))
}

fn describe_join(setup: &SetupArguments) -> Value {
    let mut join = json!({
        "command": "join_with_code",
        "code": setup.code,
        "device_name": setup.device_name,
        "role": setup.role,
    });
    if let Some(server_address) = &setup.server_address {
        join["server_address"] = json!(server_address);
    }
    join
}

fn read_words(status: &Value) -> Vec<String> {
    let mut words = Vec::new();
    let listed = status["fingerprint_words"].as_array();
    for word in listed.into_iter().flatten() {
        words.push(word.as_str().unwrap_or_default().to_owned());
    }
    words
}

fn show_words(
    terminal: &mut impl Write,
    words: &[String],
    device_name: &str,
) -> io::Result<()> {
    writeln!(terminal, "{WORDS_PREFIX}{}", words.join(" "))?;
    writeln!(
        terminal,
        "Does the other device show the same words for {device_name}? Type \
         yes and press Enter, then approve it there."
    )?;
    terminal.flush()
}

pub(super) fn ask_join_status(
    node_runtime: &NodeRuntime,
) -> Result<Value, MachineSetupProblem> {
    run_command(node_runtime, &json!({ "command": "join_status" }))
}

pub(super) fn run_command(
    node_runtime: &NodeRuntime,
    command: &Value,
) -> Result<Value, MachineSetupProblem> {
    let reply_text = node_runtime.handle_command(&command.to_string());
    let reply: Value =
        serde_json::from_str(&reply_text).map_err(NodeError::from)?;
    if let Some(answer) = reply.get("ok") {
        return Ok(answer.clone());
    }
    let refusal = reply["error"].as_str().unwrap_or(UNREADABLE_REPLY);
    if reply["error_kind"] == SERVER_UNREACHABLE_KIND {
        return Err(MachineSetupProblem::SilentServer(refusal.to_owned()));
    }
    Err(MachineSetupProblem::NodeRefusal(refusal.to_owned()))
}
