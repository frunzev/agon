use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_builders::PreparedWorkspace;
use crate::support::command_handler_properties::handler_desk::{
    read_own_device_id, read_problem, shared_workspace,
};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;

pub const FILE_LISTING_NAMES: [&str; 2] =
    ["list_repository_files", "read_repository_file"];
pub const ADDRESS_PATTERN: &str = "[a-z]{1,8}\\.test/[a-z]{1,8}/[a-z]{1,8}";

pub fn file_question(
    command: &str,
    project_id: &str,
    address: &str,
    runner_id: &str,
) -> Value {
    let mut question = json!({
        "command": command,
        "project_id": project_id,
        "repository_address": address,
        "runner_id": runner_id,
        "branch": "main",
    });
    if command == FILE_LISTING_NAMES[0] {
        question["folder"] = json!("");
    } else {
        question["path"] = json!("README.md");
    }
    question
}

#[derive(Debug)]
pub struct OwnRunner {
    pub prepared: &'static PreparedWorkspace,
    pub project_address: String,
    pub device_id: String,
}

impl OwnRunner {
    pub fn find() -> Result<Self, TestCaseError> {
        let prepared = shared_workspace()?;
        let project_address = read_project_address(prepared)?;
        let device_id = read_own_device_id(&prepared.device).map_err(fail)?;
        Ok(Self {
            prepared,
            project_address,
            device_id,
        })
    }

    pub fn ask_about_project(&self, command: &str, runner_id: &str) -> String {
        let project_id = &self.prepared.project_id;
        self.read_refusal(&file_question(
            command,
            project_id,
            &self.project_address,
            runner_id,
        ))
    }

    pub fn read_refusal(&self, question: &Value) -> String {
        read_problem(self.prepared.device.run(question))
    }
}

pub fn list_branches(
    project_id: &str,
    address: &str,
    preferred: &Value,
) -> Value {
    json!({
        "command": "list_repository_branches",
        "project_id": project_id,
        "repository_address": address,
        "preferred_runner_id": preferred,
    })
}

pub fn read_project_address(
    prepared: &PreparedWorkspace,
) -> Result<String, TestCaseError> {
    let views = prepared
        .device
        .run(&json!({
            "command": "list_projects",
            "workspace_id": prepared.workspace_id,
        }))
        .map_err(fail)?;
    read_text(&views, "/0/project/repositories/0/address").map_err(fail)
}

pub fn file_command_strategy() -> impl Strategy<Value = &'static str> {
    prop::sample::select(FILE_LISTING_NAMES.to_vec())
}
