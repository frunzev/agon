use std::fs;

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::error_description::describe;
use crate::free_port::find_free_port;
use crate::git_origin::{LOCAL_REPOSITORY_ADDRESS, create_local_origin};
use crate::json_text::read_text;
use crate::reply_success::read_success;
use crate::support::replies::handle_bytes;
use crate::support::starting::start_with;

const LINK_PORT_FILE_NAME: &str = "link-port.json";
const AGENTS_OF_EACH_KIND: usize = 2;

pub const AGENT_COUNT: usize = 2 * AGENTS_OF_EACH_KIND;

pub struct WorkingApp {
    pub port: u16,
    configuration: Value,
    workspace_id: String,
    data: TempDir,
    _origins: TempDir,
}

impl WorkingApp {
    pub fn open() -> Result<Self, String> {
        let data = TempDir::new().map_err(describe)?;
        let origins = TempDir::new().map_err(describe)?;
        create_local_origin(origins.path())?;
        let port = find_free_port()?;
        let clone_template =
            format!("file://{}/{{address}}", origins.path().display());
        let configuration = json!({
            "data_directory": data.path(),
            "machine_identity": { "named": data.path() },
            "identity_store": "hardware_or_file",
            "link_network": "this_computer",
            "app_server_port": port,
            "runner_claim_seconds": 1,
            "runner": {
                "labels": ["mac"],
                "slot_capacity": AGENT_COUNT,
                "sandbox": { "kind": "local_process" },
                "clone_url_template": clone_template,
            },
        });

        read_success(&start_with(&configuration))?;
        let account = run(&json!({
            "command": "create_hosted_account",
            "workspace_name": "acme",
            "device_name": "main-mac",
            "role": "client_and_runner",
        }))?;
        Ok(Self {
            port,
            configuration,
            workspace_id: read_text(&account, "/workspaces/0/id")?,
            data,
            _origins: origins,
        })
    }

    pub fn open_again(&self) -> Result<(), String> {
        read_success(&start_with(&self.configuration)).map(|_started| ())
    }

    pub fn read_link_port(&self) -> Result<String, String> {
        let port_path = self.data.path().join(LINK_PORT_FILE_NAME);
        fs::read_to_string(port_path).map_err(describe)
    }

    pub fn start_agents(&self) -> Result<(), String> {
        let project = run(&json!({
            "command": "create_project",
            "workspace_id": self.workspace_id,
            "name": "acme-app",
            "repositories": [{
                "address": LOCAL_REPOSITORY_ADDRESS,
                "default_branch": "main",
                "agent_access": "read_only",
            }],
        }))?;
        let task = json!({
            "workspace_id": self.workspace_id,
            "project_id": read_text(&project, "/id")?,
            "title": "Fix login",
            "details": "Work on the task",
            "doer": { "kind": "one_agent", "agent": "claude_code" },
            "runs_on": { "kind": "any_free_runner" },
            "agent_place": "local_process",
            "skills": [],
            "uses_automatic_skills": false,
            "approval_policy": "ask_before_risky_actions",
        });

        for _ in 0..AGENTS_OF_EACH_KIND {
            run(&json!({
                "command": "create_task",
                "start": "now",
                "task": task,
            }))?;
            run(&json!({
                "command": "start_agon_chat",
                "workspace_id": self.workspace_id,
                "message": "Look around",
                "choice": null,
                "runs_on": null,
            }))?;
        }
        Ok(())
    }
}

fn run(command: &Value) -> Result<Value, String> {
    read_success(&handle_bytes(command.to_string().as_bytes()))
}
