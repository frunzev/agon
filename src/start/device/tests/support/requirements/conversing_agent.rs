use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::{
    INSTALLED_AGENTS_FOLDER_NAME, log_agent_in,
};
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, write_request_file,
};
use crate::support::waiting::wait_for;

const PROGRAM_TEXT: &str = concat!(
    include_str!("../../requirements/conversing-agent-input.pl"),
    include_str!("../../requirements/conversing-agent.pl"),
);
const PROGRAM_NAMES: [&str; 3] = ["claude", "codex", "gemini"];
const GEMINI_PROGRAM: &str = "gemini";
const PROGRAM_MODE: u32 = 0o755;
const ORDER_FILE_NAME: &str = "order";
const HEARD_FILE_NAME: &str = "heard";

pub fn install_conversing_agent(home: &Path) -> Result<(), String> {
    let folder = home.join(INSTALLED_AGENTS_FOLDER_NAME);
    fs::create_dir_all(&folder).map_err(describe)?;
    for program_name in PROGRAM_NAMES {
        let program = folder.join(program_name);
        fs::write(&program, PROGRAM_TEXT).map_err(describe)?;
        let permissions = fs::Permissions::from_mode(PROGRAM_MODE);
        fs::set_permissions(program, permissions).map_err(describe)?;
    }
    log_agent_in(home, GEMINI_PROGRAM)
}

pub fn order_agent(
    records: &Path,
    agent_key: &str,
    order: &Value,
) -> Result<(), String> {
    let agent_folder = records.join(agent_key);
    let order_text = order.to_string();
    write_request_file(&agent_folder, ORDER_FILE_NAME, &order_text)?;
    let order_path = agent_folder.join(ORDER_FILE_NAME);
    wait_for(CLAIM_LIMIT, "the agent to take its order", || {
        Ok((!order_path.exists()).then_some(()))
    })
}

pub fn read_heard(
    fleet: &Fleet,
    agent_key: &str,
) -> Result<Vec<Value>, String> {
    let heard_path =
        fleet.records_folder().join(agent_key).join(HEARD_FILE_NAME);
    let mut heard = Vec::new();
    if !heard_path.exists() {
        return Ok(heard);
    }
    let heard_text = fs::read_to_string(heard_path).map_err(describe)?;
    for line in heard_text.split_inclusive('\n') {
        if line.ends_with('\n') {
            heard.push(serde_json::from_str(line).map_err(describe)?);
        }
    }
    Ok(heard)
}
