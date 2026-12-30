use std::io::{Read, Write};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::runtime_configuration::THIS_COMPUTER;
use crate::support::waiting::wait_for;

const HOST_PROGRAM: &str = env!("CARGO_BIN_EXE_orchestration_node_host");
const FINISH_LIMIT: Duration = Duration::from_secs(60);
const TEST_IDENTITY_STORE: &str = "hardware_or_file";
const RUNNER_OFF: &str = "off";
const LINE_END: u8 = b'\n';
const LINE_END_CHARACTER: char = '\n';

#[derive(Debug)]
pub struct HostRun {
    pub exit_code: Option<i32>,
    pub reply_lines: Vec<String>,
}

pub fn quiet_configuration(data_directory: &TempDir) -> Value {
    json!({
        "data_directory": data_directory.path(),
        "machine_identity": { "named": data_directory.path() },
        "identity_store": TEST_IDENTITY_STORE,
        "link_network": THIS_COMPUTER,
        "runner": RUNNER_OFF,
    })
}

pub fn join_input_lines(input_lines: &[Vec<u8>]) -> Vec<u8> {
    let mut input = Vec::new();
    for input_line in input_lines {
        input.extend_from_slice(input_line);
        input.push(LINE_END);
    }
    input
}

pub fn describe_host(input: Stdio) -> Command {
    let mut host = Command::new(HOST_PROGRAM);
    host.stdin(input)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    host
}

pub fn spawn_host(input: Stdio) -> Result<Child, String> {
    describe_host(input).spawn().map_err(describe)
}

pub fn wait_for_host_end(host: &mut Child) -> Result<Option<i32>, String> {
    let finished = wait_for(FINISH_LIMIT, "the host to finish", || {
        host.try_wait().map_err(describe)
    });
    if finished.is_err() {
        let _kill_outcome = host.kill();
        let _exit = host.wait();
    }
    finished.map(|exit| exit.code())
}

pub fn finish_host(mut host: Child) -> Result<HostRun, String> {
    let exit_code = wait_for_host_end(&mut host)?;

    let mut replies = host.stdout.take().ok_or("the host has no output")?;
    let mut reply_text = String::new();
    replies.read_to_string(&mut reply_text).map_err(describe)?;
    let reply_lines = reply_text
        .split_terminator(LINE_END_CHARACTER)
        .map(str::to_owned)
        .collect();
    Ok(HostRun {
        exit_code,
        reply_lines,
    })
}

pub fn run_host(input: &[u8]) -> Result<HostRun, String> {
    run_described_host(describe_host(Stdio::piped()), input)
}

pub fn run_described_host(
    mut described_host: Command,
    input: &[u8],
) -> Result<HostRun, String> {
    let mut host = described_host.spawn().map_err(describe)?;
    let mut commands = host.stdin.take().ok_or("the host has no input")?;
    commands.write_all(input).map_err(describe)?;
    drop(commands);
    finish_host(host)
}

pub fn parse_reply_lines(host_run: &HostRun) -> Result<Vec<Value>, String> {
    let mut replies = Vec::new();
    for reply_line in &host_run.reply_lines {
        let reply = serde_json::from_str(reply_line).map_err(describe)?;
        replies.push(reply);
    }
    Ok(replies)
}
