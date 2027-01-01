use std::time::{Duration, Instant};

use super::return_desk::{OPEN_FILE, OPEN_TEXT, ReturnDesk};
use crate::support::runner::git_support::run_git;
use crate::support::runner::support::TestResult;

const LATEST_COMMIT: [&str; 2] = ["rev-parse", "HEAD"];
const LONGEST_REFUSAL: Duration = Duration::from_mins(2);
const ENDLESS_COMMIT: &str = "object=$(echo x | git hash-object -w --stdin)\n\
     kind=blob\n\
     mode=100644\n\
     for level in 1 2 3 4 5 6 7 8 9; do\n\
     object=$(for name in 0 1 2 3 4 5 6 7 8 9; do\n\
     printf '%s %s %s\\t%s\\n' $mode $kind $object $name\n\
     done | git mktree)\n\
     kind=tree\n\
     mode=040000\n\
     done\n\
     git update-ref HEAD $(git commit-tree $object -p HEAD -m endless)\n\
     git read-tree --empty\n";

#[test]
fn test_sandbox_return_refuses_a_commit_of_endless_files() -> TestResult<()> {
    let mut desk = ReturnDesk::new(&[(OPEN_FILE, OPEN_TEXT)])?;
    desk.run_step("true")?;
    let known_commit = run_git(&desk.worktree, &LATEST_COMMIT)?;
    let started = Instant::now();

    desk.run_step(ENDLESS_COMMIT)?;

    assert!(started.elapsed() < LONGEST_REFUSAL);
    assert_eq!(run_git(&desk.worktree, &LATEST_COMMIT)?, known_commit);
    Ok(())
}
