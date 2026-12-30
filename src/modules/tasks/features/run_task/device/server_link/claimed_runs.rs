use std::collections::BTreeMap;

use agon_shared::ids::{DeviceId, WorkspaceId};

use crate::devices::NodeError;
use crate::tasks::features::run_task::find_chat_starter;
use crate::tasks::shared::{RepositoryAccessRequest, RunAssignment};

type StepRepository = (String, String);

#[derive(Clone, Debug)]
pub(super) struct ClaimedRun {
    pub(crate) workspace_id: WorkspaceId,
    pub(super) chat_starter: Option<DeviceId>,
    stored_addresses: BTreeMap<StepRepository, String>,
}

impl ClaimedRun {
    pub(crate) fn new(assignment: &RunAssignment) -> Self {
        Self {
            workspace_id: assignment.workspace_id,
            chat_starter: find_chat_starter(assignment),
            stored_addresses: BTreeMap::new(),
        }
    }

    pub(super) fn note_stored_addresses(
        &mut self,
        stored: &RunAssignment,
        opened: &RunAssignment,
    ) {
        for (stored_project, opened_project) in
            stored.project.iter().zip(&opened.project)
        {
            let stored_repositories = &stored_project.repositories;
            for (stored_repository, opened_repository) in
                stored_repositories.iter().zip(&opened_project.repositories)
            {
                let address = opened_repository.address.clone();
                self.stored_addresses.insert(
                    (opened.step_name.clone(), address),
                    stored_repository.address.clone(),
                );
            }
        }
    }

    pub(super) fn name_as_stored(
        &self,
        request: &RepositoryAccessRequest,
    ) -> Result<RepositoryAccessRequest, NodeError> {
        let address = &request.repository_address;
        let step_repository = (request.step_name.clone(), address.clone());
        let stored_address =
            self.stored_addresses.get(&step_repository).ok_or_else(|| {
                NodeError::RepositoryOutsideProject(address.clone())
            })?;
        Ok(RepositoryAccessRequest {
            repository_address: stored_address.clone(),
            ..request.clone()
        })
    }
}
