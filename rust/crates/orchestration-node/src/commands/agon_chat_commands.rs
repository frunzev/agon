use chrono::Utc;
use orchestration_api::work::TaskStart;
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::{
    RunId, TaskId, WorkspaceId, generate_uuid,
};
use orchestration_core::run::Run;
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
    FindAgonChat {},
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
    workspace_id: WorkspaceId,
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
    let chat = match command {
        AgonChatCommand::FindAgonChat {} => {
            find_latest_chat(&session, &client).await?
        }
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
            start_chat(&session, &client, workspace_id, start).await?
        }
    };
    encode_reply(&chat)
}

async fn start_chat(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    start: AgonStart,
) -> Result<Option<AgonChatView>, NodeError> {
    if start.message.trim().is_empty() {
        return Err(NodeError::EmptyText { field: "message" });
    }

    let this_device_id = session.identity.device_id();
    let details = render_agon_prompt(&this_device_id, &start.message);
    let task = build_agon_task(workspace_id, details, start);
    let saved =
        queue_task(session, client, workspace_id, &task, TaskStart::Now)
            .await?;
    Ok(view_chat(&saved.task, saved.run.as_ref()))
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
) -> Result<Option<AgonChatView>, NodeError> {
    let Some(sealed_task) = find_latest_task(client).await? else {
        return Ok(None);
    };
    let task = open_task(&session.keyring, &sealed_task)?;
    let runs = client.list_task_runs(task.id).await?;
    let latest_run = runs.iter().max_by_key(|run| run.number);
    Ok(view_chat(&task, latest_run))
}

fn view_chat(task: &Task, run: Option<&Run>) -> Option<AgonChatView> {
    let (
        TaskPlace::InWorkspace { workspace_id },
        TaskDoer::OneAgent(first_choice),
    ) = (task.place, &task.doer)
    else {
        return None;
    };

    let run = run?;
    let first_message = read_first_message(&task.details)?;
    Some(AgonChatView {
        workspace_id,
        run_id: run.id,
        first_message: first_message.to_owned(),
        choice: choose_turn_choice(first_choice, &run.chat),
        runs_on: task.runs_on.clone(),
    })
}

async fn find_latest_task(
    client: &SignedServerClient<'_>,
) -> Result<Option<Task>, NodeError> {
    let tasks = client.list_tasks().await?;
    let agon_tasks = tasks.into_iter().filter(|task| {
        task.title == AGON_TITLE
            && matches!(task.place, TaskPlace::InWorkspace { .. })
    });
    Ok(agon_tasks.max_by_key(|task| task.created_at))
}
