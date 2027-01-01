use std::collections::BTreeSet;
use std::sync::Arc;

use agon_modules::tasks::WorktreeLifetime;

use crate::support::git_support::{
    TestResult, create_origin, numbered_task_id, plan_for,
    prepare_runner_folders,
};
use crate::support::parallel_creation::create_together;

const PARALLEL_TASKS: u128 = 6;

#[test]
fn creates_worktrees_for_parallel_tasks_of_one_repository() -> TestResult<()> {
    let folders = prepare_runner_folders()?;
    let origin = create_origin(&folders, "app")?;
    let lifetime = WorktreeLifetime::PerTask;
    let mut plans = Vec::new();
    for number in 0..PARALLEL_TASKS {
        let task_id = numbered_task_id(number)?;
        let origins = [origin.clone()];
        plans.push(plan_for(&folders, task_id, "Task", lifetime, &origins)?);
    }

    let outcomes = create_together(&plans, &Arc::default());

    let mut branches = BTreeSet::new();
    for (plan, outcome) in plans.iter().zip(&outcomes) {
        assert!(outcome.is_ok(), "{outcome:?}");
        assert!(plan.repositories[0].worktree.join("README.md").exists());
        branches.insert(plan.branch.clone());
    }
    assert_eq!(branches.len(), plans.len());
    Ok(())
}
