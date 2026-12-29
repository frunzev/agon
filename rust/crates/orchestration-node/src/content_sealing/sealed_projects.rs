use orchestration_core::device::Runner;
use orchestration_core::requirement_reviews::{
    RequirementReview, RequirementReviewChoice,
};
use orchestration_core::workspace::{Project, Repository};
use orchestration_security::sealing::{WorkspaceKey, seal_address, seal_name};

use super::workspace_keyring::{UnreadableSealedText, WorkspaceKeyring};
use crate::node_error::NodeError;

pub fn seal_project(
    workspace_key: &WorkspaceKey,
    project: &Project,
) -> Result<Project, NodeError> {
    let mut repositories = Vec::new();
    for repository in &project.repositories {
        repositories.push(seal_repository(workspace_key, repository)?);
    }
    Ok(Project {
        name: seal_name(&[workspace_key], &project.name)?,
        repositories,
        ..project.clone()
    })
}

pub fn seal_repository(
    workspace_key: &WorkspaceKey,
    repository: &Repository,
) -> Result<Repository, NodeError> {
    Ok(Repository {
        address: seal_address(&[workspace_key], &repository.address)?,
        ..repository.clone()
    })
}

pub fn open_project(
    keyring: &WorkspaceKeyring,
    project: &Project,
) -> Result<Project, UnreadableSealedText> {
    let mut repositories = Vec::new();
    for repository in &project.repositories {
        repositories.push(Repository {
            address: keyring.open_address(&repository.address)?,
            ..repository.clone()
        });
    }
    Ok(Project {
        name: keyring.open_name(&project.name)?,
        repositories,
        ..project.clone()
    })
}

#[must_use]
pub fn open_projects(
    keyring: &WorkspaceKeyring,
    projects: &[Project],
) -> Vec<Project> {
    let mut opened_projects = Vec::new();
    for project in projects {
        match open_project(keyring, project) {
            Ok(opened) => opened_projects.push(opened),
            Err(UnreadableSealedText) => eprintln!(
                "project {} is left out of the list: its name or an \
                 address cannot be opened with any workspace key",
                project.id.0
            ),
        }
    }
    opened_projects
}

pub fn find_stored_repository<'project>(
    keyring: &WorkspaceKeyring,
    project: &'project mut Project,
    address: &str,
) -> Result<&'project mut Repository, NodeError> {
    let mut stored = project.repositories.iter_mut();
    let found = stored.find(|repository| {
        keyring
            .open_address(&repository.address)
            .is_ok_and(|opened| opened == address)
    });
    found
        .ok_or_else(|| NodeError::RepositoryOutsideProject(address.to_owned()))
}

#[must_use]
pub fn open_runner(keyring: &WorkspaceKeyring, runner: Runner) -> Runner {
    let cached = runner.cached_repositories.iter();
    let opened = cached.filter_map(|name| keyring.open_address(name).ok());
    Runner {
        cached_repositories: opened.collect(),
        ..runner
    }
}

pub fn open_review(
    keyring: &WorkspaceKeyring,
    review: &RequirementReview,
) -> Result<RequirementReview, UnreadableSealedText> {
    Ok(RequirementReview {
        repository_address: keyring
            .open_address(&review.repository_address)?,
        feature: keyring.open_name(&review.feature)?,
        scenario: keyring.open_name(&review.scenario)?,
        ..review.clone()
    })
}

pub fn seal_review_choice(
    workspace_key: &WorkspaceKey,
    choice: &RequirementReviewChoice,
) -> Result<RequirementReviewChoice, NodeError> {
    let address = &choice.repository_address;
    Ok(RequirementReviewChoice {
        repository_address: seal_address(&[workspace_key], address)?,
        feature: seal_name(&[workspace_key], &choice.feature)?,
        scenario: seal_name(&[workspace_key], &choice.scenario)?,
        ..choice.clone()
    })
}
