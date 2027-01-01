use std::fs;
use std::path::{Path, PathBuf};

use crate::support::error_description::describe;
use crate::support::process_survival::process_life::is_process_alive;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::waiting::wait_for;

const STARTS_FOLDER_NAME: &str = "starts";
const FOLDER_RECORD_EXTENSION: &str = "folder";
const STATUS_RECORD_EXTENSION: &str = "status";
const PROGRAM_RECORD_EXTENSION: &str = "program";
const PROMPT_RECORD_EXTENSION: &str = "prompt";
const ARGUMENTS_RECORD_EXTENSION: &str = "arguments";
const ACCOUNT_RECORD_EXTENSION: &str = "account";

#[derive(Clone, Debug)]
pub struct AgentStart {
    pub process_id: String,
    pub folder: PathBuf,
    pub status: String,
    pub program: String,
    pub prompt: String,
    pub arguments: Vec<String>,
    pub account: String,
}

fn read_sibling_record(
    folder_record: &Path,
    extension: &str,
) -> Result<String, String> {
    let record = folder_record.with_extension(extension);
    fs::read_to_string(record).map_err(describe)
}

fn read_agent_start(folder_record: &Path) -> Result<AgentStart, String> {
    let folder_text = fs::read_to_string(folder_record).map_err(describe)?;
    let program =
        read_sibling_record(folder_record, PROGRAM_RECORD_EXTENSION)?;
    let arguments =
        read_sibling_record(folder_record, ARGUMENTS_RECORD_EXTENSION)?;
    let account =
        read_sibling_record(folder_record, ACCOUNT_RECORD_EXTENSION)?;
    let process_id = folder_record.file_stem().unwrap_or_default();
    Ok(AgentStart {
        process_id: process_id.to_string_lossy().into_owned(),
        folder: PathBuf::from(folder_text.trim()),
        status: read_sibling_record(folder_record, STATUS_RECORD_EXTENSION)?,
        program: program.trim().to_owned(),
        prompt: read_sibling_record(folder_record, PROMPT_RECORD_EXTENSION)?,
        arguments: arguments.lines().map(str::to_owned).collect(),
        account: account.trim().to_owned(),
    })
}

pub fn read_agent_starts(
    records: &Path,
    agent_key: &str,
) -> Result<Vec<AgentStart>, String> {
    let starts_folder = records.join(agent_key).join(STARTS_FOLDER_NAME);
    let mut starts = Vec::new();
    let Ok(entries) = fs::read_dir(&starts_folder) else {
        return Ok(starts);
    };
    for entry in entries {
        let folder_record = entry.map_err(describe)?.path();
        let extension =
            folder_record.extension().and_then(|text| text.to_str());
        if extension == Some(FOLDER_RECORD_EXTENSION) {
            starts.push(read_agent_start(&folder_record)?);
        }
    }
    Ok(starts)
}

pub fn find_only_living_agent(
    records: &Path,
    agent_key: &str,
) -> Result<Option<AgentStart>, String> {
    let mut living_agents = Vec::new();
    for start in read_agent_starts(records, agent_key)? {
        if is_process_alive(&start.process_id).map_err(describe)? {
            living_agents.push(start);
        }
    }
    if living_agents.len() > 1 {
        return Err(format!("{} agents work at once", living_agents.len()));
    }
    Ok(living_agents.pop())
}

fn find_start_under(
    records: &Path,
    agent_key: &str,
    runner_data: &Path,
) -> Result<Option<AgentStart>, String> {
    let runner_data = runner_data.canonicalize().map_err(describe)?;
    for start in read_agent_starts(records, agent_key)? {
        let folder = start.folder.canonicalize();
        if folder.is_ok_and(|folder| folder.starts_with(&runner_data)) {
            return Ok(Some(start));
        }
    }
    Ok(None)
}

pub fn wait_for_any_start(
    records: &Path,
    agent_key: &str,
) -> Result<AgentStart, String> {
    wait_for(CLAIM_LIMIT, "the agent to start", || {
        Ok(read_agent_starts(records, agent_key)?.pop())
    })
}

pub fn wait_for_start_under(
    records: &Path,
    agent_key: &str,
    runner_data: &Path,
) -> Result<AgentStart, String> {
    wait_for(CLAIM_LIMIT, "the agent to start", || {
        find_start_under(records, agent_key, runner_data)
    })
}
