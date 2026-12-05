use std::fs;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use thiserror::Error;

use super::setup_arguments::{
    SetupArgumentProblem, SetupArguments, describe_setup_role,
    parse_setup_arguments,
};
use crate::node_error::NodeError;
use crate::node_runtime::NodeRuntime;

pub const WORDS_PREFIX: &str = "Fingerprint words: ";
const JOIN_STATUS_INTERVAL: Duration = Duration::from_millis(500);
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
    #[error("the pairing ended as {0}")]
    PairingEnded(String),
    #[error("the terminal cannot be written: {0}")]
    Terminal(#[from] io::Error),
}

pub fn set_up_machine(
    arguments: &[String],
    terminal: &mut impl Write,
) -> Result<(), MachineSetupProblem> {
    let setup = parse_setup_arguments(arguments)?;
    let configuration = fs::read_to_string(&setup.configuration_path)
        .map_err(MachineSetupProblem::UnreadableConfiguration)?;
    let node_runtime = NodeRuntime::start(&configuration)?;
    join_with_role(&node_runtime, &setup, terminal)
}

fn join_with_role(
    node_runtime: &NodeRuntime,
    setup: &SetupArguments,
    terminal: &mut impl Write,
) -> Result<(), MachineSetupProblem> {
    run_command(node_runtime, &describe_join(setup))?;
    let mut has_shown_words = false;
    loop {
        let status = run_command(
            node_runtime,
            &json!({
                "command": "join_status",
            }),
        )?;
        let words = read_words(&status);
        if !has_shown_words && !words.is_empty() {
            show_words(terminal, &words, &setup.device_name)?;
            has_shown_words = true;
        }
        let state = status["state"].as_str().unwrap_or_default();
        if state == APPROVED_STATE {
            let role_word = describe_setup_role(setup.role);
            let device_name = &setup.device_name;
            writeln!(terminal, "{device_name} is paired as {role_word}.")?;
            return Ok(());
        }
        if state != WAITING_STATE {
            return Err(MachineSetupProblem::PairingEnded(state.to_owned()));
        }
        thread::sleep(JOIN_STATUS_INTERVAL);
    }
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
        "Approve {device_name} on a paired client once it shows the same \
         words."
    )?;
    terminal.flush()
}

fn run_command(
    node_runtime: &NodeRuntime,
    command: &Value,
) -> Result<Value, MachineSetupProblem> {
    let reply_text = node_runtime.handle_command(&command.to_string());
    let reply: Value = serde_json::from_str(&reply_text).map_err(|_| {
        MachineSetupProblem::NodeRefusal(UNREADABLE_REPLY.to_owned())
    })?;
    if let Some(answer) = reply.get("ok") {
        return Ok(answer.clone());
    }
    let refusal = reply["error"].as_str().unwrap_or(UNREADABLE_REPLY);
    Err(MachineSetupProblem::NodeRefusal(refusal.to_owned()))
}
