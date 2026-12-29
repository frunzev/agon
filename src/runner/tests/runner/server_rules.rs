use std::future::pending;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use orchestration_api::work::{CreateApprovalRequest, RunEvent, StepInWork};
use orchestration_core::approval::ApprovalDecision;
use orchestration_runner::runner_server::{GivenDecision, ServerError};

use crate::event_queries::{asked_questions, has_logged};
use crate::support::TestResult;

type FolderWork = fn(&Path) -> TestResult<()>;

#[derive(Clone, Debug)]
pub enum ApprovalAnswer {
    Decide(ApprovalDecision),
    ApproveAfter(FolderWork, PathBuf),
    NeverDecide,
    Withdraw,
}

impl ApprovalAnswer {
    pub async fn decide(&self) -> Result<GivenDecision, ServerError> {
        match self {
            Self::Decide(decision) => Ok(Some(*decision)),
            Self::ApproveAfter(work, folder) => {
                work(folder).map_err(|problem| ServerError {
                    reason: problem.to_string(),
                })?;
                Ok(Some(ApprovalDecision::Approved))
            }
            Self::NeverDecide => pending().await,
            Self::Withdraw => Ok(None),
        }
    }
}

#[derive(Clone, Debug)]
pub enum CancellationRule {
    Never,
    OnceSet(Arc<AtomicBool>),
    WhenLogContains(String),
    WhenApprovalRequested,
    WhenAskedMoreThan(usize),
    WhenStepIs(String),
}

impl CancellationRule {
    pub fn is_met(
        &self,
        step: &StepInWork,
        events: &[RunEvent],
        approval_requests: &[CreateApprovalRequest],
    ) -> bool {
        match self {
            Self::Never => false,
            Self::OnceSet(is_stopped) => is_stopped.load(Ordering::Relaxed),
            Self::WhenLogContains(text) => has_logged(events, text),
            Self::WhenApprovalRequested => approval_requests
                .iter()
                .any(|request| request.run_id == Some(step.run_id)),
            Self::WhenAskedMoreThan(answer_count) => {
                asked_questions(events).len() > *answer_count
            }
            Self::WhenStepIs(step_name) => step.step_name == *step_name,
        }
    }
}
