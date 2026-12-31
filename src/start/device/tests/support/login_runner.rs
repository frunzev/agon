use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::git_origin::{
    LOCAL_REPOSITORY_ADDRESS, create_local_origin,
};
use crate::support::json_text::read_text;
use crate::support::local_app_server::create_account_command;
use crate::support::node_process::{
    EnvironmentVariable, NodeProcess, ProcessSetup,
};
use crate::support::simulated_engine::SimulatedEngine;
use crate::support::task_runs::read_done_run;
use crate::support::test_device::RUNNER_CLAIM_SECONDS;
use crate::support::test_server::TestServer;
use crate::support::waiting::wait_for;

pub const LOGIN_FIXTURES: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/login_bin");
const UNEXECUTABLE_FIXTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/unexecutable_bin"
);
pub const SYSTEM_SEARCH_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const RECORDS_VARIABLE: &str = "AGENT_RECORDS";
const CONTAINER_RUNS_FILE_NAME: &str = "container-environment";
const RUN_SEPARATOR: &str = "--- run\n";
const ENGINE_PROGRAMS: [&str; 2] = ["docker", "podman"];
const LOGIN_LIMIT: Duration = Duration::from_secs(20);
const RUN_LIMIT: Duration = Duration::from_secs(120);
const EXECUTABLE_MODE: u32 = 0o755;
const RUNNING_STATE: &str = "running";
const PROJECT_NAME: &str = "travel-app";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClaudePresence {
    Installed,
    Missing,
    NotExecutable,
}

#[derive(Debug)]
pub struct LoginRunner {
    pub server: TestServer,
    pub runner: NodeProcess,
    pub workspace_id: String,
    pub records: TempDir,
    pub data: TempDir,
    pub engine: SimulatedEngine,
    agent_place: Value,
    project_id: Option<String>,
    configuration: Value,
    environment: Vec<EnvironmentVariable>,
    _origin_root: TempDir,
    _programs: TempDir,
}

#[must_use]
pub fn container_sandbox() -> Value {
    json!({
        "kind": "container",
        "engine": "docker",
        "image": "agents-orchestration-runner:sandbox-2",
        "allowed_hosts": [],
    })
}

#[must_use]
pub fn local_sandbox() -> Value {
    json!({ "kind": "local_process" })
}

fn choose_search_path(
    presence: ClaudePresence,
    programs: &Path,
) -> Result<String, String> {
    let programs = programs.display();
    match presence {
        ClaudePresence::Installed => {
            let inherited =
                std::env::var(SEARCH_PATH_VARIABLE).map_err(describe)?;
            Ok(format!("{programs}:{LOGIN_FIXTURES}:{inherited}"))
        }
        ClaudePresence::Missing => {
            Ok(format!("{programs}:{SYSTEM_SEARCH_PATH}"))
        }
        ClaudePresence::NotExecutable => Ok(format!(
            "{programs}:{UNEXECUTABLE_FIXTURES}:{SYSTEM_SEARCH_PATH}"
        )),
    }
}

fn install_engine(
    engine: &SimulatedEngine,
    programs: &Path,
) -> Result<(), String> {
    for program in ENGINE_PROGRAMS {
        let program_path = programs.join(program);
        fs::write(&program_path, engine.describe_program())
            .map_err(describe)?;
        let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
        fs::set_permissions(program_path, executable).map_err(describe)?;
    }
    Ok(())
}

fn start_runner(
    configuration: &Value,
    environment: &[EnvironmentVariable],
) -> Result<NodeProcess, String> {
    NodeProcess::start(&ProcessSetup {
        configuration,
        environment,
    })
}

impl LoginRunner {
    pub fn start(
        sandbox: &Value,
        presence: ClaudePresence,
    ) -> Result<Self, String> {
        let server = TestServer::start()?;
        let records = TempDir::new().map_err(describe)?;
        let data = TempDir::new().map_err(describe)?;
        let origin_root = TempDir::new().map_err(describe)?;
        let programs = TempDir::new().map_err(describe)?;
        let engine = SimulatedEngine::new().map_err(describe)?;
        install_engine(&engine, programs.path())?;
        create_local_origin(origin_root.path())?;
        let clone_template =
            format!("file://{}/{{address}}", origin_root.path().display());
        let configuration = json!({
            "data_directory": data.path(),
            "machine_identity": { "named": data.path() },
            "identity_store": "hardware_or_file",
            "link_network": "this_computer",
            "runner_claim_seconds": RUNNER_CLAIM_SECONDS,
            "runner": {
                "labels": ["mac"],
                "slot_capacity": 1,
                "sandbox": sandbox,
                "clone_url_template": clone_template,
            },
        });
        let environment = vec![
            (
                SEARCH_PATH_VARIABLE,
                choose_search_path(presence, programs.path())?,
            ),
            (RECORDS_VARIABLE, records.path().display().to_string()),
        ];
        let runner = start_runner(&configuration, &environment)?;
        let setup_code = server.read_setup_code()?;
        let account = runner
            .run(&create_account_command(&server.address, &setup_code))?;
        let workspace_id = read_text(&account, "/workspaces/0/id")?;
        runner.run(&json!({
            "command": "choose_agent_offers",
            "offers": ["container", "local_process"],
            "accepts_danger": true,
        }))?;
        Ok(Self {
            server,
            runner,
            workspace_id,
            records,
            data,
            engine,
            agent_place: sandbox["kind"].clone(),
            project_id: None,
            configuration,
            environment,
            _origin_root: origin_root,
            _programs: programs,
        })
    }

    pub fn restart(self) -> Result<Self, String> {
        self.runner.stop()?;
        let runner = start_runner(&self.configuration, &self.environment)?;
        Ok(Self { runner, ..self })
    }

    pub fn restart_after_crash(self) -> Result<Self, String> {
        self.runner.crash()?;
        let runner = start_runner(&self.configuration, &self.environment)?;
        Ok(Self { runner, ..self })
    }

    pub fn run(&self, command: &Value) -> Result<Value, String> {
        self.runner.run(command)
    }

    pub fn read_login_status(&self) -> Result<Value, String> {
        self.run(&json!({ "command": "agent_login_status" }))
    }

    pub fn wait_for_login_text(&self, expected: &str) -> Result<(), String> {
        wait_for(LOGIN_LIMIT, expected, || {
            let login = self.run(&json!({ "command": "read_agent_login" }))?;
            let lines = login["lines"].to_string();
            Ok(lines.contains(expected).then_some(()))
        })
    }

    pub fn wait_for_login_end(&self) -> Result<Value, String> {
        wait_for(LOGIN_LIMIT, "the login to end", || {
            let login = self.run(&json!({ "command": "read_agent_login" }))?;
            Ok((login["state"] != RUNNING_STATE).then_some(login))
        })
    }

    pub fn log_in_through_the_terminal(
        &self,
        place: &str,
        code: &str,
    ) -> Result<Value, String> {
        self.run(&json!({
            "command": "start_agent_login",
            "agent": "claude_code",
            "place": place
        }))?;
        self.wait_for_login_text("Paste code here if prompted")?;
        self.run(&json!({
            "command": "type_agent_login",
            "keys": format!("{code}\r"),
        }))?;
        self.wait_for_login_end()
    }

    pub fn run_a_task_to_done(&mut self, title: &str) -> Result<(), String> {
        let project_id = self.find_or_create_project()?;
        let task = self.run(&json!({
            "command": "create_task",
            "start": "now",
            "task": {
                "workspace_id": self.workspace_id,
                "project_id": project_id,
                "title": title,
                "details": "Look around the repository.",
                "doer": { "kind": "one_agent", "agent": "claude_code" },
                "runs_on": { "kind": "any_free_runner" },
                "agent_place": self.agent_place,
                "skills": [],
                "uses_automatic_skills": false,
                "approval_policy": "ask_before_risky_actions",
            },
        }))?;
        let runs = self.run(&json!({
            "command": "list_runs",
            "task_id": read_text(&task, "/id")?,
        }))?;
        let run_id = read_text(&runs, "/0/id")?;
        wait_for(RUN_LIMIT, "the run to finish", || {
            let shown = self.run(&json!({
                "command": "show_run",
                "run_id": run_id,
            }))?;
            Ok(read_done_run(shown)?.map(|_| ()))
        })
    }

    pub fn read_container_runs(&self) -> Result<Vec<String>, String> {
        let path = self.records.path().join(CONTAINER_RUNS_FILE_NAME);
        let recorded = fs::read_to_string(path).map_err(describe)?;
        let runs = recorded
            .split(RUN_SEPARATOR)
            .skip(1)
            .map(str::to_owned)
            .collect();
        Ok(runs)
    }

    fn find_or_create_project(&mut self) -> Result<String, String> {
        if let Some(project_id) = &self.project_id {
            return Ok(project_id.clone());
        }
        let project = self.run(&json!({
            "command": "create_project",
            "workspace_id": self.workspace_id,
            "name": PROJECT_NAME,
            "repositories": [{
                "address": LOCAL_REPOSITORY_ADDRESS,
                "default_branch": "main",
                "agent_access": "push_after_approval",
            }],
        }))?;
        let project_id = read_text(&project, "/id")?;
        self.project_id = Some(project_id.clone());
        Ok(project_id)
    }
}
