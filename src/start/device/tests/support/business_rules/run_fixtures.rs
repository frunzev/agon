use agon_modules::devices::RunnerLink;
use agon_modules::tasks::{Run, RunStep, derive_run_status};
use agon_shared::ids::{DeviceId, RunId, TaskId};
use chrono::DateTime;
use uuid::Uuid;

pub const RUN_NUMBER: u32 = 42;

pub fn run_identifier() -> RunId {
    RunId(Uuid::from_u128(1))
}

pub fn starter() -> DeviceId {
    DeviceId("air-laptop".to_owned())
}

pub fn run_with_steps(steps: Vec<RunStep>) -> Run {
    Run {
        id: run_identifier(),
        task_id: TaskId(Uuid::nil()),
        number: RUN_NUMBER,
        status: derive_run_status(&steps),
        steps,
        log: Vec::new(),
        chat: Vec::new(),
        failure: None,
        link: RunnerLink::LocalNetwork,
        link_lost_at: None,
        agent_session: None,
        worktree_branch: None,
        started_by: starter(),
        started_at: DateTime::UNIX_EPOCH,
        finished_at: None,
        loop_rounds: Vec::new(),
        notes: Vec::new(),
    }
}
