use std::fs;

use super::return_desk::{OPEN_FILE, OPEN_TEXT, ReturnDesk};
use crate::support::runner::event_queries::branches;
use crate::support::runner::git_support::run_git;
use crate::support::runner::support::TestResult;

const THEIR_TEXT: &str = "theirs\n";
const ORIGIN: &str = "origins/local.test/acme/app.git";
const OTHER_COMPUTER: &str = "other-computer";

fn push_from_elsewhere(desk: &ReturnDesk, branch: &str) -> TestResult<()> {
    let root = desk.agent.scenario.folders.temporary.path();
    let origin = root.join(ORIGIN).display().to_string();
    let other_computer = root.join(OTHER_COMPUTER);
    let place = other_computer.display().to_string();
    run_git(root, &["clone", "--quiet", &origin, &place])?;
    run_git(&other_computer, &["switch", "--quiet", "-c", branch])?;
    fs::write(other_computer.join(OPEN_FILE), THEIR_TEXT)?;
    let committing = ["commit", "--quiet", "--all", "--message", "theirs"];
    run_git(&other_computer, &committing)?;
    run_git(&other_computer, &["push", "--quiet", "origin", branch])?;
    Ok(())
}

#[test]
fn test_sandbox_holds_the_newer_commits_it_is_told_to_merge() -> TestResult<()>
{
    let mut desk = ReturnDesk::new(&[(OPEN_FILE, OPEN_TEXT)])?;
    let first = desk.run_step("echo ours > ours.txt")?;
    let branch = branches(&first.events).remove(0);
    push_from_elsewhere(&desk, &branch)?;

    let second = desk.run_step(&format!(
        "git merge --quiet --no-edit 'origin/{branch}' && cat {OPEN_FILE}"
    ))?;

    assert!(second.output.contains(THEIR_TEXT), "{}", second.describe());
    assert_eq!(desk.read(OPEN_FILE), Some(THEIR_TEXT.to_owned()));
    assert_eq!(desk.read("ours.txt"), Some("ours\n".to_owned()));
    Ok(())
}
