use agon_shared::ids::{
    ProjectId, SkillId, TaskId, WorkspaceId, generate_uuid,
};
use agon_shared::policies::ApprovalPolicy;
use chrono::Utc;
use serde::Deserialize;
use serde_json::Value;

use super::task_views::{build_job_views, build_tasks_view};
use crate::agents::AgentPlace;
use crate::devices::{
    DeviceSession, Node, NodeError, SignedServerClient, encode_reply,
};
use crate::projects::find_project;
use crate::tasks::shared::{
    RunnerTarget, SaveTaskRequest, Schedule, Task, TaskDoer, TaskPlace,
    TaskSaved, TaskStart, TaskStatus, UpdateTaskRequest, next_run_after,
    open_run, open_task, seal_task,
};

pub const TASK_COMMAND_NAMES: [&str; 8] = [
    "list_tasks",
    "create_task",
    "update_task",
    "delete_task",
    "list_jobs",
    "create_job",
    "update_job",
    "start_task",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskArguments {
    workspace_id: WorkspaceId,
    project_id: ProjectId,
    title: String,
    details: String,
    doer: TaskDoer,
    runs_on: RunnerTarget,
    agent_place: AgentPlace,
    skills: Vec<SkillId>,
    uses_automatic_skills: bool,
    #[serde(default)]
    approval_policy: Option<ApprovalPolicy>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum TaskCommand {
    ListTasks {
        workspace_id: WorkspaceId,
    },
    CreateTask {
        task: TaskArguments,
        start: TaskStart,
    },
    UpdateTask {
        task_id: TaskId,
        task: TaskArguments,
    },
    DeleteTask {
        task_id: TaskId,
    },
    ListJobs {
        workspace_id: WorkspaceId,
    },
    CreateJob {
        task: TaskArguments,
        schedule: Schedule,
    },
    UpdateJob {
        task_id: TaskId,
        task: TaskArguments,
        schedule: Schedule,
    },
    StartTask {
        task_id: TaskId,
    },
}

pub async fn handle_task_command(
    node: &Node,
    command: TaskCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        TaskCommand::ListTasks { workspace_id } => {
            let tasks =
                list_workspace_tasks(&session, &client, workspace_id).await?;
            let runs = client.list_runs().await?;
            encode_reply(&build_tasks_view(&tasks, &runs))
        }
        TaskCommand::CreateTask { task, start } => {
            let workspace_id = task.workspace_id;
            let new_task = build_task(task, None);
            let saved =
                queue_task(&session, &client, workspace_id, &new_task, start)
                    .await?;
            encode_reply(&saved.task)
        }
        TaskCommand::ListJobs { workspace_id } => {
            let tasks =
                list_workspace_tasks(&session, &client, workspace_id).await?;
            let runs = client.list_runs().await?;
            encode_reply(&build_job_views(&tasks, &runs, Utc::now())?)
        }
        TaskCommand::CreateJob { task, schedule } => {
            next_run_after(&schedule, Utc::now())?;
            let workspace_id = task.workspace_id;
            let new_job = build_task(task, Some(schedule));
            let saved = queue_task(
                &session,
                &client,
                workspace_id,
                &new_job,
                TaskStart::Later,
            )
            .await?;
            encode_reply(&saved.task)
        }
        TaskCommand::UpdateTask { task_id, task } => {
            let workspace_id = task.workspace_id;
            let changed = Task {
                id: task_id,
                ..build_task(task, None)
            };
            let stored =
                replace_task(&session, &client, workspace_id, &changed)
                    .await?;
            encode_reply(&stored)
        }
        TaskCommand::UpdateJob {
            task_id,
            task,
            schedule,
        } => {
            next_run_after(&schedule, Utc::now())?;
            let workspace_id = task.workspace_id;
            let changed = Task {
                id: task_id,
                ..build_task(task, Some(schedule))
            };
            let stored =
                replace_task(&session, &client, workspace_id, &changed)
                    .await?;
            encode_reply(&stored)
        }
        TaskCommand::DeleteTask { task_id } => {
            client.delete_task(task_id).await?;
            Ok(Value::Null)
        }
        TaskCommand::StartTask { task_id } => {
            let run = client.start_task(task_id).await?;
            encode_reply(&open_run(&session.keyring, &run)?)
        }
    }
}

pub(super) struct WorkspaceTask {
    pub(crate) task: Task,
    pub(super) project_name: String,
}

async fn list_workspace_tasks(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
) -> Result<Vec<WorkspaceTask>, NodeError> {
    session.keyring.key_for(workspace_id)?;
    let projects = session.list_projects().await?;
    let mut workspace_tasks = Vec::new();
    for task in client.list_tasks().await? {
        let TaskPlace::InProject { project_id } = task.place else {
            continue;
        };
        let project = projects.iter().find(|project| {
            project.id == project_id && project.workspace_id == workspace_id
        });
        if let Some(project) = project {
            workspace_tasks.push(WorkspaceTask {
                task: open_task(&session.keyring, &task)?,
                project_name: project.name.clone(),
            });
        }
    }
    Ok(workspace_tasks)
}

fn build_task(arguments: TaskArguments, schedule: Option<Schedule>) -> Task {
    Task {
        id: TaskId(generate_uuid()),
        title: arguments.title,
        details: arguments.details,
        place: TaskPlace::InProject {
            project_id: arguments.project_id,
        },
        doer: arguments.doer,
        runs_on: arguments.runs_on,
        agent_place: Some(arguments.agent_place),
        skills: arguments.skills,
        uses_automatic_skills: arguments.uses_automatic_skills,
        approval_policy: arguments.approval_policy,
        schedule,
        status: TaskStatus::ToDo,
        created_at: Utc::now(),
        saved_by: None,
        proof: None,
    }
}

pub async fn queue_task(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    task: &Task,
    start: TaskStart,
) -> Result<TaskSaved, NodeError> {
    let request = SaveTaskRequest {
        task: prepare_task_upload(session, client, workspace_id, task).await?,
        start,
    };
    let saved = client.save_task(&request).await?;
    Ok(TaskSaved {
        task: open_task(&session.keyring, &saved.task)?,
        run: saved.run,
    })
}

async fn replace_task(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    task: &Task,
) -> Result<Task, NodeError> {
    let stored_tasks = client.list_tasks().await?;
    let earlier = stored_tasks
        .into_iter()
        .find(|known| known.id == task.id)
        .ok_or_else(|| NodeError::NotFound {
        kind: "task",
        identifier: task.id.0.to_string(),
    })?;
    session
        .require_confirmed(&earlier, workspace_id, "task", &earlier.title)
        .await?;
    let task = &Task {
        proof: earlier.proof,
        ..task.clone()
    };
    let request = UpdateTaskRequest {
        task: prepare_task_upload(session, client, workspace_id, task).await?,
    };
    let stored = client.update_task(task.id, &request).await?;
    Ok(open_task(&session.keyring, &stored)?)
}

async fn prepare_task_upload(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    task: &Task,
) -> Result<Task, NodeError> {
    if task.title.trim().is_empty() {
        return Err(NodeError::EmptyText {
            field: "task title",
        });
    }
    if let TaskPlace::InProject { project_id } = task.place {
        let projects = client.list_projects().await?;
        let project = find_project(&projects, project_id)?;
        if project.workspace_id != workspace_id {
            return Err(NodeError::ProjectOutsideWorkspace);
        }
    }

    let workspace_key = session.keyring.key_for(workspace_id)?;
    let sealed = seal_task(workspace_key, task)?;
    Ok(Task {
        proof: Some(session.prove(&sealed)?),
        ..sealed
    })
}
