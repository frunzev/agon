use std::sync::{Arc, Barrier};
use std::thread;

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::worktree_plan::WorktreePlan;
use orchestration_hub::worktrees::create_worktrees;

pub type WorkOutcome = Result<(), String>;

pub fn create_one(
    plan: &WorktreePlan,
    clone_locks: &CloneLocks,
) -> WorkOutcome {
    create_worktrees(plan, clone_locks)
        .map(|_prepared| ())
        .map_err(|problem| problem.to_string())
}

fn create_after_barrier(
    plan: &WorktreePlan,
    clone_locks: &CloneLocks,
    start_together: &Barrier,
) -> WorkOutcome {
    start_together.wait();
    create_one(plan, clone_locks)
}

pub fn create_together(
    plans: &[WorktreePlan],
    clone_locks: &Arc<CloneLocks>,
) -> Vec<WorkOutcome> {
    let start_together = Arc::new(Barrier::new(plans.len()));
    let mut workers = Vec::new();
    for plan in plans {
        let plan = plan.clone();
        let clone_locks = Arc::clone(clone_locks);
        let start_together = Arc::clone(&start_together);
        workers.push(thread::spawn(move || {
            create_after_barrier(&plan, &clone_locks, &start_together)
        }));
    }

    let mut outcomes = Vec::new();
    for worker in workers {
        let outcome = worker
            .join()
            .unwrap_or_else(|_| Err("a worker panicked".to_owned()));
        outcomes.push(outcome);
    }
    outcomes
}
