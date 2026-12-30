use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use agon_modules::projects::{BranchPusher, GitBranchPusher};
use agon_modules::tasks::apply_repository_patch;
use agon_shared::git::CloneWorktree;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{select, subsequence};
use proptest::test_runner::{Config, TestRunner};
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::restricted_rerun::{is_restricted, rerun_restricted};
use crate::support::runner::git_support::{
    TASK_BRANCH, check_out_worktree, commit_empty, create_bare_origin,
    read_work_patch, run_git,
};
use crate::support::runner::support::{TestResult, to_case_error};

const SETTINGS_CASES: u32 = 8;
const ENVIRONMENT_PROGRAM: &str = "/usr/bin/env";
const PERSONAL_SETTINGS: &str = "GIT_CONFIG_GLOBAL";
const DISTURBING_SETTINGS: [(&str, &str); 8] = [
    ("diff.noprefix", "true"),
    ("diff.mnemonicPrefix", "true"),
    ("diff.external", "true"),
    ("diff.context", "0"),
    ("color.ui", "always"),
    ("apply.whitespace", "fix"),
    ("apply.ignoreWhitespace", "change"),
    ("diff.srcPrefix", "from/"),
];
const TAGS_FOLLOW: (&str, &str) = ("push.followTags", "true");
const LONG_FILE: &str = "long.txt";
const LINE_COUNT: usize = 24;

struct ClonedOrigin {
    _folder: TempDir,
    worktree: CloneWorktree,
}

fn write_original_lines() -> Vec<String> {
    (0..LINE_COUNT)
        .map(|position| format!("line {position}  \n"))
        .collect()
}

fn check_out_long_file() -> TestResult<ClonedOrigin> {
    let folder = tempfile::tempdir()?;
    let original = write_original_lines().concat();
    let files = [(LONG_FILE, original.as_str())];
    let origin = create_bare_origin(folder.path(), "app", &files)?;
    let worktree = check_out_worktree(&origin, folder.path())?;
    Ok(ClonedOrigin {
        _folder: folder,
        worktree,
    })
}

fn rerun_with_own_settings(test_name: &str) -> TestResult<()> {
    let folder = tempfile::tempdir()?;
    let settings_file = folder.path().join("personal-settings");
    fs::write(&settings_file, "")?;
    let assignment =
        format!("{PERSONAL_SETTINGS}={}", settings_file.display());
    rerun_restricted(ENVIRONMENT_PROGRAM, &[&assignment], test_name)
}

fn choose_personal_settings(
    settings_file: &Path,
    settings: &[(&str, &str)],
) -> TestResult<()> {
    fs::write(settings_file, "")?;
    let file_text = settings_file.display().to_string();
    let folder = settings_file.parent().ok_or("no settings folder")?;
    for (name, setting) in settings {
        run_git(folder, &["config", "--file", &file_text, name, setting])?;
    }
    Ok(())
}

fn carry_unfinished_work(edited: &str) -> TestResult<String> {
    let started = check_out_long_file()?;
    let resumed = check_out_long_file()?;
    fs::write(started.worktree.folder.join(LONG_FILE), edited)?;
    let runtime = Runtime::new()?;
    let patch = runtime.block_on(read_work_patch(&started.worktree))?;
    let applying = apply_repository_patch(&resumed.worktree, &patch);
    runtime.block_on(applying)?;
    Ok(fs::read_to_string(resumed.worktree.folder.join(LONG_FILE))?)
}

fn push_a_tagged_commit(tag: &str) -> TestResult<String> {
    let checkout = check_out_long_file()?;
    let worktree = &checkout.worktree;
    commit_empty(&worktree.folder, "Shown to the user")?;
    let tagging = ["tag", "--annotate", "--message", "Release", tag];
    run_git(&worktree.folder, &tagging)?;

    let pushing = GitBranchPusher.push_branch(worktree, "HEAD", TASK_BRANCH);
    Runtime::new()?.block_on(pushing)?;
    run_git(&worktree.folder, &["ls-remote", "--refs", "origin"])
}

#[test]
fn test_push_branch_property_a_tag_never_goes_with_the_commits()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_own_settings(
            "run_agent::device::runner::\
             personal_git_settings_properties::\
             test_push_branch_property_\
             a_tag_never_goes_with_the_commits",
        );
    }
    let settings_file = PathBuf::from(env::var(PERSONAL_SETTINGS)?);
    choose_personal_settings(&settings_file, &[TAGS_FOLLOW])?;
    let mut runner = TestRunner::new(Config::with_cases(SETTINGS_CASES));
    runner.run(&"[a-z][a-z0-9]{0,6}", |tag| {
        let on_the_server =
            push_a_tagged_commit(&tag).map_err(to_case_error)?;

        prop_assert!(on_the_server.contains(TASK_BRANCH));
        prop_assert!(!on_the_server.contains("refs/tags/"));
        Ok(())
    })?;
    Ok(())
}

#[test]
fn test_apply_repository_patch_property_personal_settings_change_nothing()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_own_settings(
            "run_agent::device::runner::\
             personal_git_settings_properties::\
             test_apply_repository_patch_property_\
             personal_settings_change_nothing",
        );
    }
    let settings_file = PathBuf::from(env::var(PERSONAL_SETTINGS)?);
    let any_settings = subsequence(DISTURBING_SETTINGS.to_vec(), 1..4);
    let any_edits = vec((0..LINE_COUNT, "[a-z ]{0,6}[ \t]{0,2}"), 1..4);
    let mut runner = TestRunner::new(Config::with_cases(SETTINGS_CASES));
    runner.run(&(any_settings, any_edits), |(settings, edits)| {
        let mut lines = write_original_lines();
        for (position, edit) in edits {
            lines[position] = format!("{edit}\n");
        }
        let edited = lines.concat();
        choose_personal_settings(&settings_file, &settings)
            .map_err(to_case_error)?;

        let carried = carry_unfinished_work(&edited).map_err(to_case_error)?;

        prop_assert_eq!(carried, edited);
        Ok(())
    })?;
    Ok(())
}

#[test]
fn test_read_repository_patch_property_every_setting_gives_the_same_patch()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_own_settings(
            "run_agent::device::runner::\
             personal_git_settings_properties::\
             test_read_repository_patch_property_\
             every_setting_gives_the_same_patch",
        );
    }
    let settings_file = PathBuf::from(env::var(PERSONAL_SETTINGS)?);
    let cases = (select(DISTURBING_SETTINGS.to_vec()), "[a-z]{1,8}");
    let mut runner = TestRunner::new(Config::with_cases(SETTINGS_CASES));
    runner.run(&cases, |(setting, edit)| {
        let checkout = check_out_long_file().map_err(to_case_error)?;
        fs::write(checkout.worktree.folder.join(LONG_FILE), &edit)?;
        let runtime = Runtime::new()?;
        choose_personal_settings(&settings_file, &[])
            .map_err(to_case_error)?;
        let plain_patch = runtime
            .block_on(read_work_patch(&checkout.worktree))
            .map_err(to_case_error)?;
        choose_personal_settings(&settings_file, &[setting])
            .map_err(to_case_error)?;

        let patch = runtime
            .block_on(read_work_patch(&checkout.worktree))
            .map_err(to_case_error)?;

        prop_assert_eq!(patch, plain_patch);
        Ok(())
    })?;
    Ok(())
}
