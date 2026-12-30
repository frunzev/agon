use agon_shared::ids::{DeviceId, ProjectId};
use serde::Serialize;

use super::file_holders::ask_holder_for_files;
#[cfg(feature = "runner")]
use super::own_copy_reading::holds_own_copy;
use super::repository_holders::{
    RepositoryHolder, find_repository_holders, order_file_sources,
};
use crate::devices::{Device, DeviceSession, Node, NodeError};
use crate::projects::shared::parse_repository_address;
use crate::tasks::{FileAnswer, FileRequest, RepositoryReference, Runner};

const UNEXPECTED_ANSWER: &str = "the runner answered another question";

pub(super) struct SourceSearch<'search> {
    pub(crate) node: &'search Node,
    pub(crate) session: &'search DeviceSession,
    pub(super) runners: &'search [Runner],
    pub(crate) devices: &'search [Device],
    pub(super) preferred_runner_id: Option<&'search DeviceId>,
}

#[derive(Debug, Serialize)]
pub(super) struct SourceRunner {
    device_id: DeviceId,
    name: String,
}

#[derive(Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(super) enum RepositorySourceView {
    Available {
        runner: SourceRunner,
        branches: Vec<String>,
        task_branches: Vec<String>,
    },
    Unavailable {
        holders: Vec<RepositoryHolder>,
    },
}

pub(super) async fn require_project_repository(
    session: &DeviceSession,
    project_id: ProjectId,
    typed_address: &str,
) -> Result<RepositoryReference, NodeError> {
    let address = parse_repository_address(typed_address)?;
    let projects = session.list_projects().await?;
    let project = projects
        .iter()
        .find(|project| project.id == project_id)
        .ok_or_else(|| NodeError::NotFound {
            kind: "project",
            identifier: project_id.0.to_string(),
        })?;
    let holds_repository = project
        .repositories
        .iter()
        .any(|listed| listed.address == address);
    if !holds_repository {
        return Err(NodeError::RepositoryOutsideProject(address));
    }
    Ok(RepositoryReference {
        project_id,
        address,
    })
}

pub(super) async fn open_repository_source(
    search: &SourceSearch<'_>,
    repository: &RepositoryReference,
) -> Result<RepositorySourceView, NodeError> {
    let devices = search.devices;
    let address = &repository.address;
    let holders = find_repository_holders(search.runners, devices, address);
    #[cfg(feature = "runner")]
    let own_copy = find_own_copy(search, address)?;
    #[cfg(not(feature = "runner"))]
    let own_copy: Option<RepositoryHolder> = None;
    let sources = order_file_sources(
        &holders,
        own_copy.as_ref(),
        search.preferred_runner_id,
    );
    let mut last_problem = None;
    for source in &sources {
        let runner = find_runner_device(devices, &source.device_id)?;
        let request = FileRequest::ListBranches {
            repository: repository.clone(),
        };
        let asking =
            ask_holder_for_files(search.node, search.session, runner, request);
        let answer = match asking.await {
            Ok(answer) => answer,
            Err(problem) => {
                last_problem = Some(problem);
                continue;
            }
        };
        let FileAnswer::Branches { branches } = answer else {
            return Err(unexpected_answer());
        };
        return Ok(RepositorySourceView::Available {
            runner: SourceRunner {
                device_id: source.device_id.clone(),
                name: source.name.clone(),
            },
            branches: branches.branches,
            task_branches: branches.task_branches,
        });
    }
    match last_problem {
        Some(problem) => Err(problem),
        None => Ok(RepositorySourceView::Unavailable { holders }),
    }
}

#[cfg(feature = "runner")]
fn find_own_copy(
    search: &SourceSearch<'_>,
    address: &str,
) -> Result<Option<RepositoryHolder>, NodeError> {
    let device_files = search.node.device_files();
    let cache_root = device_files.repository_cache_directory();
    let this_device_id = &search.session.account.device.id;
    if !holds_own_copy(&cache_root, this_device_id, address)? {
        return Ok(None);
    }
    let this_device = find_runner_device(search.devices, this_device_id)?;
    Ok(Some(RepositoryHolder {
        device_id: this_device.id.clone(),
        name: this_device.name.clone(),
        last_seen: this_device.last_seen,
        online: true,
    }))
}

pub fn find_runner_device<'devices>(
    devices: &'devices [Device],
    runner_id: &DeviceId,
) -> Result<&'devices Device, NodeError> {
    devices
        .iter()
        .find(|device| &device.id == runner_id && !device.revoked)
        .ok_or_else(|| NodeError::NotFound {
            kind: "runner",
            identifier: runner_id.0.clone(),
        })
}

pub(super) fn unexpected_answer() -> NodeError {
    NodeError::MalformedLinkMessage(UNEXPECTED_ANSWER.to_owned())
}
