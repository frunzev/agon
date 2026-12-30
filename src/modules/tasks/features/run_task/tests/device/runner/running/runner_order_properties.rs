use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use agon_modules::projects::NewerCommitsProblem;
use agon_modules::tasks::WorkingSteps;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::runner::git_support::{
    clone_working_copy, commit_empty, list_pushed_branches, run_git,
};
use crate::support::runner::shared_tasks::{CatchingUp, SharedTask};
use crate::support::runner::support::{TestResult, to_case_error};

type Commits = BTreeSet<String>;

const ORDER_CASES: u32 = 6;
const RUNNER_COUNT: usize = 3;
const MOST_TURNS: usize = 5;
const MOST_COMMITS: usize = 2;

#[derive(Clone, Copy, Debug)]
struct Turn {
    runner_number: usize,
    commit_count: usize,
    is_pushed: bool,
    is_main_ahead: bool,
    is_folder_removed: bool,
}

struct TurnRecord {
    catching_up: CatchingUp,
    commits: Commits,
    pushed_commits: Commits,
    origin_commits: Commits,
    last_commits: Commits,
}

fn any_turn() -> impl Strategy<Value = Turn> {
    let marks = (any::<bool>(), any::<bool>(), any::<bool>());
    (0..RUNNER_COUNT, 0..=MOST_COMMITS, marks).prop_map(
        |(runner_number, commit_count, marks)| Turn {
            runner_number,
            commit_count,
            is_pushed: marks.0,
            is_main_ahead: marks.1,
            is_folder_removed: marks.2,
        },
    )
}

fn list_commits(repository: &Path, revision: &str) -> TestResult<Commits> {
    let commits = run_git(repository, &["rev-list", revision])?;
    Ok(commits.lines().map(ToString::to_string).collect())
}

fn list_pushed_commits(origin: &Path, branch: &str) -> TestResult<Commits> {
    let pushed_branches = list_pushed_branches(origin)?;
    if pushed_branches.iter().any(|pushed| pushed == branch) {
        return list_commits(origin, branch);
    }
    Ok(Commits::new())
}

fn move_main_ahead(main_copy: &Path) -> TestResult<()> {
    commit_empty(main_copy, "Main goes on")?;
    run_git(main_copy, &["push", "--quiet", "origin", "main"])?;
    Ok(())
}

fn remove_task_folders(
    task: &SharedTask,
    runner_number: usize,
) -> TestResult<()> {
    let roots = task.configure_runner(runner_number)?.worktree_roots;
    if roots.worktrees_root.exists() {
        fs::remove_dir_all(&roots.worktrees_root)?;
    }
    Ok(())
}

fn play_turn(
    task: &SharedTask,
    main_copy: &Path,
    turn: Turn,
) -> TestResult<TurnRecord> {
    if turn.is_main_ahead {
        move_main_ahead(main_copy)?;
    }
    if turn.is_folder_removed {
        remove_task_folders(task, turn.runner_number)?;
    }

    let copy = task.prepare_on(turn.runner_number)?;
    let folder = &copy.worktree.folder;
    let catching_up = copy.catch_up(&WorkingSteps::default())?;
    let commits = list_commits(folder, "HEAD")?;
    let pushed_commits = list_pushed_commits(&task.origin, &copy.branch)?;
    let origin_commits = list_commits(&task.origin, "--all")?;

    let subject = format!("Work of runner {}", turn.runner_number);
    for _ in 0..turn.commit_count {
        commit_empty(folder, &subject)?;
    }
    if turn.is_pushed && catching_up.is_ok() {
        copy.push()?;
    }
    let last_commits = list_commits(folder, "HEAD")?;
    Ok(TurnRecord {
        catching_up,
        commits,
        pushed_commits,
        origin_commits,
        last_commits,
    })
}

fn check_turn(
    record: &TurnRecord,
    known_commits: &Commits,
) -> Result<(), TestCaseError> {
    let own_commits: Commits = known_commits
        .difference(&record.origin_commits)
        .cloned()
        .collect();
    let has_every_push = record.pushed_commits.is_subset(known_commits);
    let has_to_say_why = !own_commits.is_empty() && !has_every_push;

    prop_assert!(own_commits.is_subset(&record.commits));
    match &record.catching_up {
        Ok(_) => {
            prop_assert!(!has_to_say_why);
            prop_assert!(record.pushed_commits.is_subset(&record.commits));
        }
        Err(NewerCommitsProblem::OwnCommits) => {
            prop_assert!(has_to_say_why);
            prop_assert_eq!(&record.commits, known_commits);
        }
        Err(problem) => return Err(to_case_error(problem)),
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ORDER_CASES))]

    #[test]
    fn test_take_newer_commits_property_no_order_loses_or_hides_a_commit(
        turns in vec(any_turn(), 2..=MOST_TURNS),
    ) {
        let task =
            SharedTask::titled("shared-work", &[]).map_err(to_case_error)?;
        let main_folder = task.folders.temporary.path().join("main-copy");
        let main_copy = clone_working_copy(&task.origin, &main_folder)
            .map_err(to_case_error)?;
        let mut known_commits = vec![Commits::new(); RUNNER_COUNT];

        for turn in turns {
            let record =
                play_turn(&task, &main_copy, turn).map_err(to_case_error)?;

            check_turn(&record, &known_commits[turn.runner_number])?;
            known_commits[turn.runner_number] = record.last_commits;
        }
    }
}
