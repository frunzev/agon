use agon_shared::ids::{DeviceId, ProjectId, WorkspaceId, generate_uuid};
use agon_shared::names::validate_name;
use agon_shared::policies::ApprovalPolicy;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::local_folder_checks::{
    check_local_folder, require_folder_on_this_device,
};
use super::local_folder_creation::create_local_folder;
use super::project_saving::{
    add_repository, change_project, change_repository, remove_repository,
    save_new_project,
};
use crate::devices::{Node, NodeError, encode_reply};
use crate::projects::shared::{
    AgentAccess, Project, Repository, find_project, parse_repository_address,
};
use crate::tasks::{Task, TaskPlace, TaskStatus};

pub const PROJECT_COMMAND_NAMES: [&str; 10] = [
    "list_projects",
    "create_project",
    "update_project",
    "delete_project",
    "list_repositories",
    "create_repository",
    "update_repository",
    "remove_repository",
    "check_local_folder",
    "create_local_folder",
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepositoryInput {
    address: String,
    default_branch: String,
    agent_access: AgentAccess,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ProjectCommand {
    ListProjects {
        workspace_id: WorkspaceId,
    },
    CreateProject {
        workspace_id: WorkspaceId,
        name: String,
        repositories: Vec<RepositoryInput>,
        #[serde(default)]
        approval_policy: Option<ApprovalPolicy>,
    },
    UpdateProject {
        project_id: ProjectId,
        name: String,
        approval_policy: Option<ApprovalPolicy>,
    },
    DeleteProject {
        project_id: ProjectId,
    },
    ListRepositories {
        project_id: ProjectId,
    },
    CreateRepository {
        project_id: ProjectId,
        repository: RepositoryInput,
    },
    UpdateRepository {
        project_id: ProjectId,
        repository: RepositoryInput,
    },
    RemoveRepository {
        project_id: ProjectId,
        address: String,
    },
    CheckLocalFolder {
        path: String,
    },
    CreateLocalFolder {
        parent: String,
        name: String,
    },
}

#[derive(Debug, Serialize)]
struct ProjectView {
    project: Project,
    task_count: usize,
    running_task_count: usize,
}

pub async fn handle_project_command(
    node: &Node,
    command: ProjectCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let device_id = session.identity.device_id();
    match command {
        ProjectCommand::ListProjects { workspace_id } => {
            session.keyring.key_for(workspace_id)?;
            let projects = session.list_projects().await?;
            let tasks = session.client().list_tasks().await?;
            encode_reply(&build_project_views(&projects, &tasks, workspace_id))
        }
        ProjectCommand::CreateProject {
            workspace_id,
            name,
            repositories,
            approval_policy,
        } => {
            validate_name(&name)?;
            let mut checked_repositories = Vec::new();
            for repository in &repositories {
                let checked = check_repository(repository, &device_id)?;
                checked_repositories.push(checked);
            }
            let project = Project {
                id: ProjectId(generate_uuid()),
                workspace_id,
                name,
                repositories: checked_repositories,
                approval_policy,
                proof: None,
            };
            encode_reply(&save_new_project(&session, &project).await?)
        }
        ProjectCommand::UpdateProject {
            project_id,
            name,
            approval_policy,
        } => {
            validate_name(&name)?;
            let changing =
                change_project(&session, project_id, &name, approval_policy);
            encode_reply(&changing.await?)
        }
        ProjectCommand::DeleteProject { project_id } => {
            session.client().delete_project(project_id).await?;
            Ok(Value::Null)
        }
        ProjectCommand::ListRepositories { project_id } => {
            let projects = session.list_projects().await?;
            let project = find_project(&projects, project_id)?;
            encode_reply(&project.repositories)
        }
        ProjectCommand::CreateRepository {
            project_id,
            repository,
        } => {
            let checked_repository =
                check_repository(&repository, &device_id)?;
            add_repository(&session, project_id, &checked_repository).await?;
            encode_reply(&checked_repository)
        }
        ProjectCommand::UpdateRepository {
            project_id,
            repository,
        } => {
            let checked_repository =
                check_repository(&repository, &device_id)?;
            let changing =
                change_repository(&session, project_id, checked_repository);
            encode_reply(&changing.await?)
        }
        ProjectCommand::RemoveRepository {
            project_id,
            address,
        } => {
            let address = parse_repository_address(&address)?;
            let project =
                remove_repository(&session, project_id, &address).await?;
            encode_reply(&project.repositories)
        }
        ProjectCommand::CheckLocalFolder { path } => {
            encode_reply(&check_local_folder(&device_id, &path)?)
        }
        ProjectCommand::CreateLocalFolder { parent, name } => {
            encode_reply(&create_local_folder(&device_id, &parent, &name)?)
        }
    }
}

fn check_repository(
    repository: &RepositoryInput,
    device_id: &DeviceId,
) -> Result<Repository, NodeError> {
    let default_branch = repository.default_branch.trim();
    if default_branch.is_empty() {
        return Err(NodeError::EmptyText {
            field: "default branch",
        });
    }
    let address = parse_repository_address(&repository.address)?;
    require_folder_on_this_device(device_id, &address)?;
    Ok(Repository {
        address,
        default_branch: default_branch.to_owned(),
        agent_access: repository.agent_access,
    })
}

fn build_project_views(
    projects: &[Project],
    tasks: &[Task],
    workspace_id: WorkspaceId,
) -> Vec<ProjectView> {
    let workspace_projects = projects
        .iter()
        .filter(|project| project.workspace_id == workspace_id);
    let mut project_views = Vec::new();
    for project in workspace_projects {
        let project_place = TaskPlace::InProject {
            project_id: project.id,
        };
        let project_tasks: Vec<&Task> = tasks
            .iter()
            .filter(|task| task.place == project_place)
            .collect();
        let running_task_count = project_tasks
            .iter()
            .filter(|task| task.status == TaskStatus::Running)
            .count();
        project_views.push(ProjectView {
            project: project.clone(),
            task_count: project_tasks.len(),
            running_task_count,
        });
    }
    project_views
}
