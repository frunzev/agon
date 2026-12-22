use orchestration_core::run::{Run, RunStatus};
use orchestration_core::run_lifecycle::is_run_finished;
use orchestration_core::task::TaskStatus;

pub fn status_shown_for(run_status: RunStatus) -> TaskStatus {
    match run_status {
        RunStatus::Queued | RunStatus::Running => TaskStatus::Running,
        RunStatus::WaitingForApproval => TaskStatus::WaitingForApproval,
        RunStatus::Failed => TaskStatus::Failed,
        RunStatus::Cancelled => TaskStatus::ToDo,
        RunStatus::Done => TaskStatus::Done,
    }
}

pub fn count_active_runs(runs: &[Run]) -> usize {
    let mut active_count = 0;
    for run in runs {
        if !is_run_finished(run.status) {
            active_count += 1;
        }
    }
    active_count
}
