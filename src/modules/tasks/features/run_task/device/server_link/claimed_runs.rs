use std::collections::BTreeMap;

use agon_shared::ids::{DeviceId, RunId, WorkspaceId};
use thiserror::Error;

use crate::devices::NodeError;
use crate::tasks::features::run_task::find_chat_starter;
use crate::tasks::shared::{RepositoryAccessRequest, RunAssignment};

type StepRepository = (String, String);

#[derive(Debug, Error)]
#[error(
    "the app server says that a run that already works here belongs to others"
)]
struct MovedRun;

#[derive(Debug, Default)]
pub struct ClaimedRuns {
    runs: BTreeMap<RunId, ClaimedRun>,
}

impl ClaimedRuns {
    pub fn remember(
        &mut self,
        stored: &RunAssignment,
        opened: &RunAssignment,
    ) -> Result<(), NodeError> {
        let entry = self.runs.entry(opened.run.id);
        let known = entry.or_insert_with(|| ClaimedRun::new(opened));
        if !known.has_the_readers_of(opened) {
            return Err(NodeError::Elsewhere(Box::new(MovedRun)));
        }
        known.note_stored_addresses(stored, opened);
        Ok(())
    }

    #[must_use]
    pub fn find_workspace(&self, run_id: RunId) -> Option<WorkspaceId> {
        self.find(run_id).map(|run| run.workspace_id)
    }

    #[must_use]
    pub fn find_chat_starter(&self, run_id: RunId) -> Option<&DeviceId> {
        self.find(run_id)?.chat_starter.as_ref()
    }

    pub(super) fn find(&self, run_id: RunId) -> Option<&ClaimedRun> {
        self.runs.get(&run_id)
    }
}

#[derive(Clone, Debug)]
pub(super) struct ClaimedRun {
    pub(super) workspace_id: WorkspaceId,
    pub(super) chat_starter: Option<DeviceId>,
    stored_addresses: BTreeMap<StepRepository, String>,
}

impl ClaimedRun {
    fn new(assignment: &RunAssignment) -> Self {
        Self {
            workspace_id: assignment.workspace_id,
            chat_starter: find_chat_starter(assignment),
            stored_addresses: BTreeMap::new(),
        }
    }

    fn has_the_readers_of(&self, assignment: &RunAssignment) -> bool {
        self.workspace_id == assignment.workspace_id
            && self.chat_starter == find_chat_starter(assignment)
    }

    fn note_stored_addresses(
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
