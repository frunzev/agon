use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use proptest::prelude::*;

use crate::git_support::{
    RunnerFolders, create_origin, numbered_task_id, plan_for,
    prepare_runner_folders,
};
use crate::parallel_creation::{WorkOutcome, create_one, create_together};

const GIT_CASES: u32 = 3;
const TIME_LIMIT: Duration = Duration::from_secs(60);
const README_NAME: &str = "README.md";

fn fail(problem: &impl ToString) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

fn prepare_folders() -> Result<RunnerFolders, TestCaseError> {
    prepare_runner_folders().map_err(|problem| fail(&problem))
}

fn plan_tasks(
    folders: &RunnerFolders,
    task_count: u128,
    origins: &[PathBuf],
) -> Result<Vec<WorktreePlan>, TestCaseError> {
    let mut plans = Vec::new();
    for number in 0..task_count {
        let task_id =
            numbered_task_id(number + 1).map_err(|problem| fail(&problem))?;
        let lifetime = WorktreeLifetime::PerTask;
        let plan = plan_for(folders, task_id, "Task", lifetime, origins)
            .map_err(|problem| fail(&problem))?;
        plans.push(plan);
    }
    Ok(plans)
}

fn create_origins(
    folders: &RunnerFolders,
    origin_count: usize,
) -> Result<Vec<PathBuf>, TestCaseError> {
    let mut origins = Vec::new();
    for number in 0..origin_count {
        let origin = create_origin(folders, &format!("app{number}"))
            .map_err(|problem| fail(&problem))?;
        origins.push(origin);
    }
    Ok(origins)
}

fn finish_in_time(
    work: impl FnOnce() -> WorkOutcome + Send + 'static,
) -> Result<WorkOutcome, TestCaseError> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || sender.send(work()));
    receiver
        .recv_timeout(TIME_LIMIT)
        .map_err(|_| TestCaseError::fail("the work waited on a held lock"))
}

fn has_readme(plan: &WorktreePlan) -> bool {
    plan.repositories
        .iter()
        .all(|repository| repository.worktree.join(README_NAME).exists())
}

fn expect_parallel_tasks_succeed(
    task_count: u128,
    origin_count: usize,
) -> Result<(), TestCaseError> {
    let folders = prepare_folders()?;
    let origins = create_origins(&folders, origin_count)?;
    let plans = plan_tasks(&folders, task_count, &origins)?;

    let outcomes = create_together(&plans, &Arc::default());

    for (plan, outcome) in plans.iter().zip(&outcomes) {
        prop_assert_eq!(outcome, &Ok(()));
        prop_assert!(has_readme(plan));
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_lock_for_property_parallel_tasks_of_one_clone_all_succeed(
        task_count in 2_u128..5,
    ) {
        expect_parallel_tasks_succeed(task_count, 1)?;
    }

    #[test]
    fn test_lock_for_property_failed_steps_release_the_clone(
        blocker_text in "[a-z ]{0,12}",
    ) {
        let folders = prepare_folders()?;
        let origins = create_origins(&folders, 1)?;
        let plan = plan_tasks(&folders, 1, &origins)?.remove(0);
        let worktree = plan.repositories[0].worktree.clone();
        let blocker = worktree.join(README_NAME);
        fs::create_dir_all(&worktree).map_err(|problem| fail(&problem))?;
        fs::write(&blocker, blocker_text).map_err(|problem| fail(&problem))?;
        let clone_locks = Arc::new(CloneLocks::default());

        let blocked = create_one(&plan, &clone_locks);
        fs::remove_dir_all(&worktree).map_err(|problem| fail(&problem))?;
        let retried_plan = plan.clone();
        let retried = finish_in_time(move || {
            create_one(&retried_plan, &clone_locks)
        })?;

        prop_assert!(blocked.is_err());
        prop_assert_eq!(retried, Ok(()));
        prop_assert!(has_readme(&plan));
    }

    #[test]
    fn test_create_worktrees_property_a_kept_folder_waits_for_no_clone(
        origin_count in 1_usize..3,
    ) {
        let folders = prepare_folders()?;
        let origins = create_origins(&folders, origin_count)?;
        let plan = plan_tasks(&folders, 1, &origins)?.remove(0);
        let clone_locks = Arc::new(CloneLocks::default());
        let created = create_one(&plan, &clone_locks);
        let mut clones_in_use = Vec::new();
        for repository in &plan.repositories {
            let clone_lock = clone_locks.lock_for(&repository.cached_clone);
            clones_in_use.push(clone_lock.blocking_lock_owned());
        }

        let kept_plan = plan.clone();
        let reused =
            finish_in_time(move || create_one(&kept_plan, &clone_locks))?;

        prop_assert_eq!(created, Ok(()));
        prop_assert_eq!(reused, Ok(()));
        prop_assert!(has_readme(&plan));
    }
}
