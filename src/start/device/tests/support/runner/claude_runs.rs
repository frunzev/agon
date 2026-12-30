use std::path::PathBuf;

use agon_modules::projects::AgentAccess;
use agon_modules::tasks::{
    RunAssignment, RunEvent, RunOutcome, RunnerConfiguration, Task,
};
use agon_shared::policies::ApprovalPolicy;
use proptest::prelude::*;

use crate::support::runner::assignments::{
    assignment_for, claude_task, workspace_assignment_for,
};
use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::executor_support::RUN_NUMBER;
use crate::support::runner::fake_agent::{
    AgentFolders, has_agent_records, local_configuration,
    prepare_agent_folders,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::git_support::{create_bare_origin, repository_at};
use crate::support::runner::mix_execution::plan_task_folder;
use crate::support::runner::quiet_server_execution::{
    QuietRun, execute_on_server,
};
use crate::support::runner::support::{TestResult, to_case_error};

const REPOSITORY_NAME: &str = "app";

pub struct ClaudeScenario {
    pub folders: AgentFolders,
    pub configuration: RunnerConfiguration,
    pub assignment: RunAssignment,
}

pub struct ClaudeRun {
    pub outcome: RunOutcome,
    pub events: Vec<RunEvent>,
    pub approval_request_count: usize,
    pub skill_proposal_count: usize,
}

impl ClaudeScenario {
    pub fn in_project(
        title: &str,
        approval_policy: ApprovalPolicy,
    ) -> TestResult<Self> {
        let task = task_asking(title, approval_policy);
        let assignment = assignment_for(task, None, Vec::new(), RUN_NUMBER)?;
        Self::with_assignment(prepare_agent_folders()?, assignment)
    }

    pub fn in_workspace(
        title: &str,
        approval_policy: ApprovalPolicy,
    ) -> TestResult<Self> {
        let task = task_asking(title, approval_policy);
        let assignment = workspace_assignment_for(task, RUN_NUMBER)?;
        Self::with_assignment(prepare_agent_folders()?, assignment)
    }

    pub fn in_repository(
        title: &str,
        files: &[(&str, &str)],
    ) -> TestResult<Self> {
        let folders = prepare_agent_folders()?;
        let origin = create_bare_origin(
            folders.temporary.path(),
            REPOSITORY_NAME,
            files,
        )?;
        let repository = repository_at(&origin, AgentAccess::ReadOnly);
        let task = claude_task(RUN_NUMBER, title);
        let assignment =
            assignment_for(task, None, vec![repository], RUN_NUMBER)?;
        Self::with_assignment(folders, assignment)
    }

    fn with_assignment(
        folders: AgentFolders,
        assignment: RunAssignment,
    ) -> TestResult<Self> {
        Ok(Self {
            configuration: local_configuration(&folders, 1)?,
            folders,
            assignment,
        })
    }

    pub fn task_folder(&self) -> TestResult<PathBuf> {
        plan_task_folder(&self.configuration, &self.assignment)
    }

    pub fn worktree(&self) -> TestResult<PathBuf> {
        Ok(self.task_folder()?.join(REPOSITORY_NAME))
    }

    pub fn run_quietly(&self) -> TestResult<ClaudeRun> {
        self.run_on(FakeServer::with_queue(Vec::new()))
    }

    pub fn check_run_fails_before_agent_starts(
        &self,
    ) -> Result<String, TestCaseError> {
        let run = self.run_quietly().map_err(to_case_error)?;

        let mut reasons = failure_reasons(&run.events);
        let has_records =
            has_agent_records(&self.folders).map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(reasons.len(), 1);
        prop_assert!(!has_records);
        Ok(reasons.remove(0))
    }

    pub fn run_on(&self, server: FakeServer) -> TestResult<ClaudeRun> {
        let assignment = self.assignment.clone();
        let run_id = assignment.run.id;
        let QuietRun { server, outcome } =
            execute_on_server(server, &self.configuration, assignment)?;
        Ok(ClaudeRun {
            outcome,
            events: server.events_of(run_id),
            approval_request_count: server.approval_requests().len(),
            skill_proposal_count: server.skill_proposals().len(),
        })
    }
}

fn task_asking(title: &str, approval_policy: ApprovalPolicy) -> Task {
    Task {
        approval_policy: Some(approval_policy),
        ..claude_task(RUN_NUMBER, title)
    }
}
