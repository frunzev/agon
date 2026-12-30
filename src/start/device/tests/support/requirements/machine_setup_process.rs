use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::json;

use crate::support::error_description::describe;
use crate::support::requirements::runner_process::RUNNER_CLAIM_SECONDS;

const SETUP_PROGRAM: &str = env!("CARGO_BIN_EXE_orchestration_node_setup");
const CONFIGURATION_FILE_NAME: &str = "node-configuration.json";
const RUNNER_LABEL: &str = "mac";
pub const SETUP_LIMIT: Duration = Duration::from_secs(60);
const EXIT_CHECK_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Debug)]
pub struct SetupRequest<'request> {
    pub data_folder: &'request Path,
    pub role_word: &'request str,
    pub device_name: &'request str,
    pub code: &'request str,
    pub server_address: &'request str,
    pub environment: &'request BTreeMap<String, String>,
}

#[derive(Debug)]
pub struct SetupProcess {
    child: Child,
    keyboard: ChildStdin,
    output_lines: Receiver<String>,
    error_reading: Option<JoinHandle<String>>,
}

#[derive(Clone, Debug)]
pub struct FinishedSetup {
    pub succeeded: bool,
    pub output: String,
    pub error_output: String,
}

fn write_configuration(data_folder: &Path) -> Result<String, String> {
    let configuration = json!({
        "data_directory": data_folder,
        "machine_identity": { "named": data_folder },
        "identity_store": "hardware_or_file",
        "link_network": "this_computer",
        "runner_claim_seconds": RUNNER_CLAIM_SECONDS,
        "runner": {
            "labels": [RUNNER_LABEL],
            "slot_capacity": 1,
            "sandbox": { "kind": "local_process" },
        },
    });
    let path = data_folder.join(CONFIGURATION_FILE_NAME);
    fs::write(&path, configuration.to_string()).map_err(describe)?;
    Ok(path.display().to_string())
}

fn build_setup_command(request: &SetupRequest<'_>) -> Result<Command, String> {
    let configuration_path = write_configuration(request.data_folder)?;
    let mut command = Command::new(SETUP_PROGRAM);
    command
        .args(["--configuration", &configuration_path])
        .args(["--role", request.role_word])
        .args(["--name", request.device_name])
        .args(["--code", request.code])
        .args(["--server-address", request.server_address])
        .env_clear()
        .envs(request.environment)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(command)
}

fn forward_lines(output: impl Read, lines: &mpsc::Sender<String>) {
    for line in BufReader::new(output).lines() {
        let Ok(line) = line else {
            return;
        };
        if lines.send(line).is_err() {
            return;
        }
    }
}

fn read_all(mut output: impl Read) -> String {
    let mut text = String::new();
    let _read_outcome = output.read_to_string(&mut text);
    text
}

impl SetupProcess {
    pub fn start(request: &SetupRequest<'_>) -> Result<Self, String> {
        let mut child =
            build_setup_command(request)?.spawn().map_err(describe)?;
        let keyboard = child.stdin.take().ok_or("nothing can be typed")?;
        let output = child.stdout.take().ok_or("the setup has no output")?;
        let errors = child.stderr.take().ok_or("the setup has no errors")?;
        let (line_sender, output_lines) = mpsc::channel();
        thread::spawn(move || forward_lines(output, &line_sender));
        let error_reading = thread::spawn(move || read_all(errors));
        Ok(Self {
            child,
            keyboard,
            output_lines,
            error_reading: Some(error_reading),
        })
    }

    pub fn type_line(&mut self, line: &str) -> Result<(), String> {
        writeln!(self.keyboard, "{line}").map_err(describe)
    }

    pub fn wait_for_line_starting_with(
        &self,
        prefix: &str,
    ) -> Result<String, String> {
        let deadline = Instant::now() + SETUP_LIMIT;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            match self.output_lines.recv_timeout(left) {
                Ok(line) if line.starts_with(prefix) => return Ok(line),
                Ok(_) => {}
                Err(RecvTimeoutError::Timeout) => {
                    return Err(format!("the terminal never showed {prefix}"));
                }
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(format!("the setup ended before {prefix}"));
                }
            }
        }
    }

    pub fn wait_for_end(mut self) -> Result<FinishedSetup, String> {
        let status = self.wait_for_exit()?;
        let mut output = String::new();
        for line in &self.output_lines {
            output.push_str(&line);
            output.push('\n');
        }
        let error_reading =
            self.error_reading.take().ok_or("the errors were read")?;
        let error_output = error_reading
            .join()
            .map_err(|_| "the error reader stopped".to_owned())?;
        Ok(FinishedSetup {
            succeeded: status.success(),
            output,
            error_output,
        })
    }

    fn wait_for_exit(&mut self) -> Result<ExitStatus, String> {
        let deadline = Instant::now() + SETUP_LIMIT;
        while Instant::now() < deadline {
            if let Some(status) = self.child.try_wait().map_err(describe)? {
                return Ok(status);
            }
            thread::sleep(EXIT_CHECK_INTERVAL);
        }
        Err("the setup command did not end".to_owned())
    }
}

impl Drop for SetupProcess {
    fn drop(&mut self) {
        let _kill_outcome = self.child.kill();
        let _exit = self.child.wait();
    }
}
