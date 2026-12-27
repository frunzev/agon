use std::fs;
use std::path::{Path, PathBuf};

use orchestration_hub::clone_worktrees::CloneWorktree;
use orchestration_runner::git_command::GitError;
use orchestration_runner::uncommitted_changes::commit_uncommitted_changes;
use orchestration_runner::unfinished_work::{
    UnfinishedWorkError, read_repository_patch,
};
use proptest::prelude::*;
use proptest::sample::select;
use tokio::runtime::Runtime;

use crate::git_support::run_git;
use crate::leftover_changes::{
    CREATED_CONTENT, CREATED_FILE_NAMES, CheckedOutRepository,
    ProjectAgentsFile, check_out_repository, files_in_last_commit,
};
use crate::planted_programs::{plant_link, plant_program};
use crate::support::{TestResult, to_case_error};

const PLANTED_CASES: u32 = 6;
const SUBJECT: &str = "build: changes from Codex";
const COMMIT_HOOKS: [&str; 3] =
    ["post-commit", "prepare-commit-msg", "reference-transaction"];
const FILTER_SETTING: &str = "filter.planted.clean";
const MONITOR_SETTING: &str = "core.fsmonitor";
const FILTERED_NAMES: &str = "* filter=planted\n";
const WRITTEN_BY_COMMITS: [&str; 3] = ["COMMIT_EDITMSG", "index", "logs/HEAD"];

struct PlantedCheckout {
    checkout: CheckedOutRepository,
    program: PathBuf,
    marker: PathBuf,
}

impl PlantedCheckout {
    fn prepare() -> TestResult<Self> {
        let checkout = check_out_repository(ProjectAgentsFile::Absent)?;
        let folder = checkout.worktree.with_file_name("planted");
        let program = folder.join("program");
        let marker = folder.join("ran-on-the-host");
        plant_program(&program, &marker)?;
        Ok(Self {
            checkout,
            program,
            marker,
        })
    }

    fn worktree(&self) -> &Path {
        &self.checkout.worktree
    }

    fn clone_worktree(&self) -> &CloneWorktree {
        &self.checkout.clone_worktree
    }

    fn find_record(&self) -> TestResult<PathBuf> {
        let record = run_git(self.worktree(), &["rev-parse", "--git-dir"])?;
        Ok(PathBuf::from(record))
    }

    fn plant_settings(&self, repository: &Path) -> TestResult<()> {
        let program = self.program.display().to_string();
        for setting in [FILTER_SETTING, MONITOR_SETTING] {
            run_git(repository, &["config", setting, &program])?;
        }
        Ok(())
    }

    fn plant_hook(&self, git_folder: &Path, hook: &str) -> TestResult<()> {
        plant_program(&git_folder.join("hooks").join(hook), &self.marker)?;
        Ok(())
    }

    fn swap_for_own_repository(&self, hook: &str) -> TestResult<()> {
        let worktree = self.worktree();
        fs::remove_file(worktree.join(".git"))?;
        run_git(worktree, &["init", "--quiet"])?;
        run_git(worktree, &["add", "--all"])?;
        run_git(worktree, &["commit", "--quiet", "--message", "Own"])?;
        fs::write(worktree.join(".gitattributes"), FILTERED_NAMES)?;
        self.plant_hook(&worktree.join(".git"), hook)?;
        self.plant_settings(worktree)
    }

    fn name_other_common_folder(&self, hook: &str) -> TestResult<()> {
        let worktree = self.worktree();
        let record = self.find_record()?;
        let other_clone = self.program.with_file_name("other-clone");
        let other_text = other_clone.display().to_string();
        run_git(worktree, &["clone", "--quiet", ".", &other_text])?;
        let git_folder = other_clone.join(".git");
        self.plant_hook(&git_folder, hook)?;
        self.plant_settings(&other_clone)?;
        fs::write(worktree.join(".gitattributes"), FILTERED_NAMES)?;
        let pointer = format!("{}\n", git_folder.display());
        fs::write(record.join("commondir"), pointer)?;
        Ok(())
    }

    fn link_outside(&self, git_file: &str, text: &str) -> TestResult<PathBuf> {
        let outside_file = self.program.with_file_name("outside");
        fs::write(&outside_file, text)?;
        plant_link(&self.find_record()?.join(git_file), &outside_file)?;
        Ok(outside_file)
    }

    fn refuses_changes(&self, file_name: &str) -> TestResult<bool> {
        fs::remove_file(&self.marker).unwrap_or_default();
        fs::write(self.worktree().join(file_name), CREATED_CONTENT)?;
        let clone_worktree = self.clone_worktree();
        let runtime = Runtime::new()?;

        let patch = runtime.block_on(read_repository_patch(clone_worktree));
        let committing = commit_uncommitted_changes(clone_worktree, SUBJECT);
        let committed = runtime.block_on(committing);

        let is_patch_refused = matches!(
            patch,
            Err(UnfinishedWorkError::Git(problem)) if is_refusal(&problem)
        );
        let is_commit_refused =
            committed.is_err_and(|problem| is_refusal(&problem));
        Ok(is_patch_refused && is_commit_refused)
    }
}

fn is_refusal(problem: &GitError) -> bool {
    matches!(
        problem,
        GitError::NoOwnRepository(_) | GitError::GitFolder(_)
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PLANTED_CASES))]

    #[test]
    fn test_commit_uncommitted_changes_property_planted_hooks_never_run(
        hook in select(COMMIT_HOOKS.to_vec()),
        file_name in CREATED_FILE_NAMES,
    ) {
        let planted = PlantedCheckout::prepare().map_err(to_case_error)?;
        let clone_worktree = planted.clone_worktree();
        planted
            .plant_hook(&clone_worktree.clone_git_folder, hook)
            .map_err(to_case_error)?;
        let worktree = planted.worktree();
        fs::write(worktree.join(&file_name), CREATED_CONTENT)?;
        let runtime = Runtime::new()?;

        runtime
            .block_on(commit_uncommitted_changes(clone_worktree, SUBJECT))
            .map_err(to_case_error)?;

        prop_assert!(!planted.marker.exists());
        let committed =
            files_in_last_commit(worktree).map_err(to_case_error)?;
        prop_assert!(committed.contains(&file_name));
    }

    #[test]
    fn test_find_git_folder_property_a_swapped_repository_is_refused(
        hook in select(COMMIT_HOOKS.to_vec()),
        file_name in CREATED_FILE_NAMES,
    ) {
        let planted = PlantedCheckout::prepare().map_err(to_case_error)?;
        planted.swap_for_own_repository(hook).map_err(to_case_error)?;

        let is_refused =
            planted.refuses_changes(&file_name).map_err(to_case_error)?;

        prop_assert!(!planted.marker.exists());
        prop_assert!(is_refused);
    }

    #[test]
    fn test_find_git_folder_property_another_common_folder_is_refused(
        hook in select(COMMIT_HOOKS.to_vec()),
        file_name in CREATED_FILE_NAMES,
    ) {
        let planted = PlantedCheckout::prepare().map_err(to_case_error)?;
        planted.name_other_common_folder(hook).map_err(to_case_error)?;

        let is_refused =
            planted.refuses_changes(&file_name).map_err(to_case_error)?;

        prop_assert!(!planted.marker.exists());
        prop_assert!(is_refused);
    }

    #[test]
    fn test_run_git_property_files_outside_stay_as_they_are(
        git_file in select(WRITTEN_BY_COMMITS.to_vec()),
        private_text in "[a-z]{1,20}",
        file_name in CREATED_FILE_NAMES,
    ) {
        let planted = PlantedCheckout::prepare().map_err(to_case_error)?;
        let outside_file = planted
            .link_outside(git_file, &private_text)
            .map_err(to_case_error)?;

        let is_refused =
            planted.refuses_changes(&file_name).map_err(to_case_error)?;

        prop_assert_eq!(fs::read_to_string(outside_file)?, private_text);
        prop_assert!(is_refused);
    }
}
