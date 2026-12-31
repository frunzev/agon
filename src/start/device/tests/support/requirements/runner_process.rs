use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::host_process::{wait_for_host_exit, write_command};
use crate::support::reply_success::read_success;
use crate::support::requirements::agent_programs::build_search_path;

const HOST_PROGRAM: &str = env!("CARGO_BIN_EXE_orchestration_node_host");
const RECORDS_VARIABLE: &str = "AGENT_RECORDS";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const HOME_VARIABLE: &str = "HOME";
const SHELL_VARIABLE: &str = "SHELL";
const SHELL_PROGRAM: &str = "/bin/sh";
const PROMPT_VARIABLE: &str = "PS1";
const NO_PROMPT: &str = "";
pub const STANDARD_RUNNER_LABEL: &str = "mac";
pub const STANDARD_SLOT_CAPACITY: u32 = 1;
pub const RUNNER_CLAIM_SECONDS: u64 = 1;
pub const RUNNER_IMAGE: &str = "agents-orchestration-runner:sandbox-2";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartingPlace {
    #[default]
    ThisComputer,
    Container,
    NeverChosen,
}

#[derive(Clone, Copy, Debug)]
pub struct RunnerFolders<'folders> {
    pub identity: &'folders Path,
    pub runner_data: &'folders Path,
    pub home: &'folders Path,
    pub origin_root: &'folders Path,
    pub records: &'folders Path,
    pub starting_place: StartingPlace,
}

#[derive(Debug)]
pub struct RunnerProcess {
    child: Child,
    commands: Option<ChildStdin>,
    replies: BufReader<ChildStdout>,
}

impl RunnerProcess {
    pub fn start(
        folders: RunnerFolders<'_>,
        labels: &[String],
        slot_capacity: u32,
        claim_seconds: u64,
    ) -> Result<Self, String> {
        let inherited_path =
            std::env::var(SEARCH_PATH_VARIABLE).map_err(describe)?;
        let search_path = build_search_path(folders.home, &inherited_path);
        let mut host = Command::new(HOST_PROGRAM);
        host.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .env(SEARCH_PATH_VARIABLE, search_path)
            .env(HOME_VARIABLE, folders.home)
            .env(SHELL_VARIABLE, SHELL_PROGRAM)
            .env(PROMPT_VARIABLE, NO_PROMPT)
            .env(RECORDS_VARIABLE, folders.records);
        let mut child = host.spawn().map_err(describe)?;

        let commands = child.stdin.take().ok_or("the host has no input")?;
        let replies = child.stdout.take().ok_or("the host has no output")?;
        let mut process = Self {
            child,
            commands: Some(commands),
            replies: BufReader::new(replies),
        };
        let start = describe_runner_start(
            folders,
            labels,
            slot_capacity,
            claim_seconds,
        );
        read_success(&process.send(&start)?)?;
        Ok(process)
    }

    pub fn run(&mut self, command: &Value) -> Result<Value, String> {
        let reply = self.send(command)?;
        read_success(&reply)
    }

    pub fn quit(mut self) -> Result<(), String> {
        drop(self.commands.take());
        wait_for_host_exit(&mut self.child).map(|_exit| ())
    }

    pub fn kill(mut self) {
        let _kill_outcome = self.child.kill();
    }

    fn send(&mut self, message: &Value) -> Result<Value, String> {
        write_command(&mut self.commands, message)?;
        let mut reply_line = String::new();
        let read_length =
            self.replies.read_line(&mut reply_line).map_err(describe)?;
        if read_length == 0 {
            return Err("the host process ended".to_owned());
        }
        serde_json::from_str(&reply_line).map_err(describe)
    }
}

impl Drop for RunnerProcess {
    fn drop(&mut self) {
        drop(self.commands.take());
        let _ended_by_itself = wait_for_host_exit(&mut self.child);
        let _kill_outcome = self.child.kill();
        let _exit = self.child.wait();
    }
}

fn describe_runner_start(
    folders: RunnerFolders<'_>,
    labels: &[String],
    slot_capacity: u32,
    claim_seconds: u64,
) -> Value {
    let clone_template =
        format!("file://{}/{{address}}", folders.origin_root.display());
    let mut configuration = json!({
        "data_directory": folders.runner_data,
        "machine_identity": { "named": folders.identity },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner_claim_seconds": claim_seconds,
    });
    let sandbox = match folders.starting_place {
        StartingPlace::NeverChosen => return configuration,
        StartingPlace::ThisComputer => json!({ "kind": "local_process" }),
        StartingPlace::Container => json!({
            "kind": "container",
            "engine": "docker",
            "image": RUNNER_IMAGE,
            "allowed_hosts": [],
        }),
    };
    configuration["runner"] = json!({
        "labels": labels,
        "slot_capacity": slot_capacity,
        "sandbox": sandbox,
        "clone_url_template": clone_template,
    });
    configuration
}
