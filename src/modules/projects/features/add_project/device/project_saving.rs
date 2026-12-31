use agon_shared::encryption::seal_name;
use agon_shared::ids::ProjectId;
use agon_shared::policies::ApprovalPolicy;

use crate::devices::{DeviceSession, NodeError};
use crate::projects::shared::{
    AddRepositoryRequest, Project, RemoveRepositoryRequest, Repository,
    SaveProjectRequest, find_project, find_stored_repository, open_project,
    seal_project, seal_repository,
};

const PROJECT_KIND: &str = "project";

pub(super) async fn save_new_project(
    session: &DeviceSession,
    project: &Project,
) -> Result<Project, NodeError> {
    let mut earlier = Vec::new();
    for repository in &project.repositories {
        refuse_listed(&earlier, repository)?;
        earlier.push(repository.clone());
    }
    let workspace_key = session.keyring.key_for(project.workspace_id)?;
    save_stored(session, seal_project(workspace_key, project)?).await
}

pub(super) async fn change_project(
    session: &DeviceSession,
    project_id: ProjectId,
    name: &str,
    approval_policy: Option<ApprovalPolicy>,
) -> Result<Project, NodeError> {
    let stored = read_stored_project(session, project_id).await?;
    let workspace_key = session.keyring.key_for(stored.workspace_id)?;
    let changed = Project {
        name: seal_name(&[workspace_key], name)?,
        approval_policy,
        ..stored
    };
    save_stored(session, changed).await
}

pub(super) async fn add_repository(
    session: &DeviceSession,
    project_id: ProjectId,
    repository: &Repository,
) -> Result<(), NodeError> {
    let mut stored = read_stored_project(session, project_id).await?;
    let opened = open_project(&session.keyring, &stored)?;
    refuse_listed(&opened.repositories, repository)?;
    let workspace_key = session.keyring.key_for(stored.workspace_id)?;
    let sealed_repository = seal_repository(workspace_key, repository)?;
    stored.repositories.push(sealed_repository.clone());
    let request = AddRepositoryRequest {
        repository: sealed_repository,
        proof: Some(session.prove(&stored)?),
    };
    session.client().add_repository(project_id, &request).await
}

pub(super) async fn change_repository(
    session: &DeviceSession,
    project_id: ProjectId,
    changed: Repository,
) -> Result<Project, NodeError> {
    let mut stored = read_stored_project(session, project_id).await?;
    let address = &changed.address;
    let listed =
        find_stored_repository(&session.keyring, &mut stored, address)?;
    *listed = Repository {
        address: listed.address.clone(),
        ..changed
    };
    save_stored(session, stored).await
}

pub(super) async fn remove_repository(
    session: &DeviceSession,
    project_id: ProjectId,
    address: &str,
) -> Result<Project, NodeError> {
    let mut stored = read_stored_project(session, project_id).await?;
    let listed =
        find_stored_repository(&session.keyring, &mut stored, address)?;
    let sealed_address = listed.address.clone();
    stored
        .repositories
        .retain(|kept| kept.address != sealed_address);
    let request = RemoveRepositoryRequest {
        address: sealed_address,
        proof: Some(session.prove(&stored)?),
    };
    let client = session.client();
    let left = client.remove_repository(project_id, &request).await?;
    Ok(open_project(&session.keyring, &left)?)
}

async fn read_stored_project(
    session: &DeviceSession,
    project_id: ProjectId,
) -> Result<Project, NodeError> {
    let stored_projects = session.client().list_projects().await?;
    let stored = find_project(&stored_projects, project_id)?;
    let (workspace_id, name) = (stored.workspace_id, &stored.name);
    session
        .require_confirmed(stored, workspace_id, PROJECT_KIND, name)
        .await?;
    Ok(stored.clone())
}

async fn save_stored(
    session: &DeviceSession,
    project: Project,
) -> Result<Project, NodeError> {
    let proof = Some(session.prove(&project)?);
    let request = SaveProjectRequest {
        project: Project { proof, ..project },
    };
    session.client().save_project(&request).await?;
    Ok(open_project(&session.keyring, &request.project)?)
}

fn refuse_listed(
    listed: &[Repository],
    added: &Repository,
) -> Result<(), NodeError> {
    let is_listed = listed
        .iter()
        .any(|repository| repository.address == added.address);
    if is_listed {
        return Err(NodeError::RepositoryListed(added.address.clone()));
    }
    Ok(())
}
