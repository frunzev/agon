use chrono::Utc;
use orchestration_api::work::TaskStart;
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::{
    RunId, TaskId, WorkspaceId, generate_uuid,
};
use orchestration_core::task::{Task, TaskDoer, TaskPlace, TaskStatus};
use orchestration_core::turn_choice::choose_turn_choice;
use orchestration_core::workflow::AgentKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::agon_prompt::{read_first_message, render_agon_prompt};
use super::task_commands::queue_task;
use crate::command_reply::encode_reply;
use crate::content_sealing::open_task;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;
use crate::server_client::SignedServerClient;

pub(super) const AGON_CHAT_COMMAND_NAMES: [&str; 2] =
    ["find_agon_chat", "start_agon_chat"];
const AGON_TITLE: &str = "Agon";
const DEFAULT_AGENT: AgentKind = AgentKind::ClaudeCode;

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum AgonChatCommand {
    FindAgonChat {
        workspace_id: WorkspaceId,
    },
    StartAgonChat {
        workspace_id: WorkspaceId,
        message: String,
        choice: Option<AgentChoice>,
        runs_on: Option<RunnerTarget>,
    },
}

#[derive(Debug)]
struct AgonStart {
    message: String,
    choice: AgentChoice,
    runs_on: RunnerTarget,
}

#[derive(Debug, Serialize)]
struct AgonChatView {
    run_id: RunId,
    first_message: String,
    choice: AgentChoice,
    runs_on: RunnerTarget,
}

pub(super) async fn handle_agon_chat_command(
    node: &Node,
    command: AgonChatCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    let workspace_id = match command {
        AgonChatCommand::FindAgonChat { workspace_id } => workspace_id,
        AgonChatCommand::StartAgonChat {
            workspace_id,
            message,
            choice,
            runs_on,
        } => {
            let start = AgonStart {
                message,
                choice: choice.unwrap_or(AgentChoice::plain(DEFAULT_AGENT)),
                runs_on: runs_on.unwrap_or(RunnerTarget::AnyFreeRunner),
            };
            start_chat(&session, &client, workspace_id, start).await?;
            workspace_id
        }
    };
    encode_reply(&find_latest_chat(&session, &client, workspace_id).await?)
}

async fn start_chat(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    start: AgonStart,
) -> Result<(), NodeError> {
    if start.message.trim().is_empty() {
        return Err(NodeError::EmptyText { field: "message" });
    }

    let this_device_id = session.identity.device_id();
    let details =
        render_agon_prompt(workspace_id, &this_device_id, &start.message);
    let task = build_agon_task(workspace_id, details, start);
    queue_task(session, client, workspace_id, &task, TaskStart::Now).await?;
    Ok(())
}

fn build_agon_task(
    workspace_id: WorkspaceId,
    details: String,
    start: AgonStart,
) -> Task {
    Task {
        id: TaskId(generate_uuid()),
        title: AGON_TITLE.to_owned(),
        details,
        place: TaskPlace::InWorkspace { workspace_id },
        doer: TaskDoer::OneAgent(start.choice),
        runs_on: start.runs_on,
        agent_place: None,
        skills: Vec::new(),
        uses_automatic_skills: false,
        approval_policy: Some(ApprovalPolicy::NeverAsk),
        schedule: None,
        status: TaskStatus::ToDo,
        created_at: Utc::now(),
    }
}

async fn find_latest_chat(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
) -> Result<Option<AgonChatView>, NodeError> {
    let Some(task) = find_latest_task(session, client, workspace_id).await?
    else {
        return Ok(None);
    };
    let runs = client.list_task_runs(task.id).await?;
    let latest_run = runs.iter().max_by_key(|run| run.number);
    let first_message = read_first_message(&task.details);
    let (Some(run), Some(first_message)) = (latest_run, first_message) else {
        return Ok(None);
    };
    let TaskDoer::OneAgent(first_choice) = &task.doer else {
        return Ok(None);
    };
    Ok(Some(AgonChatView {
        run_id: run.id,
        first_message: first_message.to_owned(),
        choice: choose_turn_choice(first_choice, &run.chat),
        runs_on: task.runs_on.clone(),
    }))
}

async fn find_latest_task(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
) -> Result<Option<Task>, NodeError> {
    let agon_place = TaskPlace::InWorkspace { workspace_id };
    let mut latest: Option<Task> = None;
    for sealed_task in client.list_tasks().await? {
        if sealed_task.place != agon_place {
            continue;
        }
        let task = open_task(&session.keyring, &sealed_task)?;
        let is_newer = latest
            .as_ref()
            .is_none_or(|earlier| task.created_at > earlier.created_at);
        if task.title == AGON_TITLE && is_newer {
            latest = Some(task);
        }
    }
    Ok(latest)
}
