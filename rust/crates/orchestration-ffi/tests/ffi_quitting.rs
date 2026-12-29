#![cfg(all(unix, feature = "runner", feature = "app-server"))]

#[path = "../../orchestration-node/tests/node/support/error_description.rs"]
mod error_description;
#[path = "../../orchestration-node/tests/node/support/free_port.rs"]
mod free_port;
#[path = "../../orchestration-node/tests/node/support/git_origin.rs"]
mod git_origin;
#[path = "../../orchestration-node/tests/node/support/json_text.rs"]
mod json_text;
#[path = "../../orchestration-hub/tests/process_survival/process_life.rs"]
mod process_life;
#[path = "../../orchestration-node/tests/node/support/reply_success.rs"]
mod reply_success;
mod support;
#[path = "../../orchestration-node/tests/node/support/test_rerun.rs"]
mod test_rerun;
#[path = "../../orchestration-node/tests/node/support/waiting.rs"]
mod waiting;
#[path = "support/working_app.rs"]
mod working_app;

use std::env;
use std::fs::{self, Permissions};
use std::net::{Ipv4Addr, TcpListener};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use error_description::describe;
use orchestration_ffi::orchestration_stop;
use process_life::is_process_alive;
use reply_success::read_success;
use serde_json::{Value, json};
use support::replies::{handle_bytes, is_defined_reply, take_reply};
use tempfile::TempDir;
use test_rerun::{is_rerun, rerun_alone};
use waiting::wait_for;
use working_app::{AGENT_COUNT, WorkingApp};

const AGENTS_TEST_NAME: &str =
    "test_orchestration_stop_property_ends_every_agent_and_question";
const HANGING_TEST_NAME: &str =
    "test_orchestration_stop_property_a_hanging_program_holds_it_briefly";
const AGENT_PROGRAM: &str = "claude";
const SANDBOX_FOLDER: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../orchestration-node/tests/fixtures/sandbox_bin",
);
const WORKING_AGENT: &str = r#"#!/bin/sh
[ "$1" = auth ] && exec echo '{"loggedIn": true}'
: > unfinished-work
ln -s "$PWD" "$AGENT_RECORDS/${AGENT_PROCESS:-$$}"
for line_number in $(seq 600); do
  [ -f "$AGENT_RECORDS/release" ] && exit
  echo "line $line_number"
  sleep 0.05
done
"#;
const HANGING_PROGRAM: &str = r#"#!/bin/sh
: > "$AGENT_RECORDS/asked"
for look_number in $(seq 300); do
  [ -f "$AGENT_RECORDS/release" ] && exit
  sleep 0.1
done
"#;
const EXECUTABLE_MODE: u32 = 0o755;
const RECORDS_VARIABLE: &str = "AGENT_RECORDS";
const RELEASE_FILE_NAME: &str = "release";
const ASKED_FILE_NAME: &str = "asked";
const WORK_FILE_NAME: &str = "unfinished-work";
const QUESTION_COUNT: usize = 3;
const OPENING_TIME: Duration = Duration::from_millis(500);
const START_LIMIT: Duration = Duration::from_secs(60);
const QUITTING_LIMIT: Duration = Duration::from_secs(10);

fn rerun_with_program(program: &str, test_name: &str) -> Result<(), String> {
    let programs = TempDir::new().map_err(describe)?;
    let records = TempDir::new().map_err(describe)?;
    let home = TempDir::new().map_err(describe)?;
    let program_path = programs.path().join(AGENT_PROGRAM);
    fs::write(&program_path, program).map_err(describe)?;
    let executable = Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(program_path, executable).map_err(describe)?;

    let search_path = format!(
        "{}:{SANDBOX_FOLDER}:/usr/bin:/bin",
        programs.path().display(),
    );
    let test_program = env::current_exe().map_err(describe)?;
    let mut rerun = Command::new(test_program);
    rerun
        .env("PATH", search_path)
        .env("HOME", home.path())
        .env("SHELL", "/bin/sh")
        .env(RECORDS_VARIABLE, records.path());
    rerun_alone(rerun, test_name).map(|_logged_text| ())
}

fn find_records() -> Result<PathBuf, String> {
    let records = env::var(RECORDS_VARIABLE).map_err(describe)?;
    Ok(PathBuf::from(records))
}

fn list_living_agents(records: &Path) -> Result<Vec<PathBuf>, String> {
    let mut living_agents = Vec::new();
    for record in fs::read_dir(records).map_err(describe)? {
        let record = record.map_err(describe)?;
        let process_id = record.file_name().to_string_lossy().into_owned();
        if is_process_alive(&process_id).map_err(describe)? {
            living_agents.push(record.path());
        }
    }
    Ok(living_agents)
}

fn ask_until_refused() -> Value {
    let mut seen_sequence = json!(0);
    loop {
        let question =
            json!({ "command": "poll_events", "after": seen_sequence });
        let reply = handle_bytes(question.to_string().as_bytes());
        if reply["ok"].is_null() {
            return reply;
        }
        seen_sequence = reply["ok"]["latest_sequence"].clone();
    }
}

fn open_questions() -> Result<Vec<JoinHandle<Value>>, String> {
    let mut questions = Vec::new();
    for _ in 0..QUESTION_COUNT {
        questions.push(thread::spawn(ask_until_refused));
    }
    thread::sleep(OPENING_TIME);
    if questions.iter().any(JoinHandle::is_finished) {
        return Err("a question was refused before the quit".to_owned());
    }
    Ok(questions)
}

fn quit_in_time() -> Result<(), String> {
    let (reply_sender, reply_receiver) = mpsc::channel();
    thread::spawn(move || reply_sender.send(take_reply(orchestration_stop())));
    let reply = reply_receiver.recv_timeout(QUITTING_LIMIT);
    read_success(&reply.map_err(describe)?).map(|_success| ())
}

fn ensure_refused(questions: Vec<JoinHandle<Value>>) -> Result<(), String> {
    wait_for(QUITTING_LIMIT, "the end of every question", || {
        let has_ended = questions.iter().all(JoinHandle::is_finished);
        Ok(has_ended.then_some(()))
    })?;
    for question in questions {
        let reply = question.join().map_err(|_| "a question panicked")?;
        let is_refused = reply["error"].is_string();
        assert!(is_refused && is_defined_reply(&reply), "{reply}");
    }
    Ok(())
}

#[test]
fn test_orchestration_stop_property_ends_every_agent_and_question()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_with_program(WORKING_AGENT, AGENTS_TEST_NAME);
    }

    let records = find_records()?;
    let app = WorkingApp::open()?;
    let link_port = app.read_link_port()?;
    app.start_agents()?;
    let agents = wait_for(START_LIMIT, "all agents to work", || {
        let agents = list_living_agents(&records)?;
        Ok((agents.len() == AGENT_COUNT).then_some(agents))
    })?;
    let questions = open_questions()?;

    let quitting = quit_in_time();
    let living_agents = list_living_agents(&records);
    fs::write(records.join(RELEASE_FILE_NAME), "").map_err(describe)?;

    quitting?;
    assert_eq!(living_agents, Ok(Vec::new()));
    for agent in agents {
        assert!(agent.join(WORK_FILE_NAME).exists(), "its work is gone");
    }
    ensure_refused(questions)?;
    TcpListener::bind((Ipv4Addr::LOCALHOST, app.port)).map_err(describe)?;

    app.open_again()?;
    assert_eq!(app.read_link_port()?, link_port);
    quit_in_time()
}

#[test]
fn test_orchestration_stop_property_a_hanging_program_holds_it_briefly()
-> Result<(), String> {
    if !is_rerun() {
        return rerun_with_program(HANGING_PROGRAM, HANGING_TEST_NAME);
    }

    let records = find_records()?;
    let _app = WorkingApp::open()?;
    wait_for(START_LIMIT, "the question to the agent program", || {
        Ok(records.join(ASKED_FILE_NAME).exists().then_some(()))
    })?;
    let questions = open_questions()?;

    let quitting = quit_in_time();
    fs::write(records.join(RELEASE_FILE_NAME), "").map_err(describe)?;

    quitting?;
    ensure_refused(questions)
}
