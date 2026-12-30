use std::io;
use std::process::Command;

use proptest::test_runner::TestCaseError;

fn run_branch_check(name: &str) -> Result<bool, io::Error> {
    let outside_any_repository = tempfile::tempdir()?;
    let output = Command::new("git")
        .args(["check-ref-format", "--branch", name])
        .current_dir(outside_any_repository.path())
        .output()?;
    Ok(output.status.success())
}

pub fn ask_git(name: &str) -> Result<bool, TestCaseError> {
    run_branch_check(name)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}
