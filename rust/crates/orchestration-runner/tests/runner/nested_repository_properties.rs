use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

use orchestration_runner::agents_file::AGENTS_FILE_NAME;
use orchestration_runner::git_command::GitError;
use orchestration_runner::uncommitted_changes::commit_uncommitted_changes;
use orchestration_runner::unfinished_work::read_repository_patch;
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::git_support::run_git;
use crate::leftover_changes::{
    CREATED_CONTENT, CREATED_FILE_NAMES, CheckedOutRepository,
    ProjectAgentsFile, check_out_repository, files_in_last_commit,
};
use crate::planted_programs::plant_program;
use crate::support::{TestResult, to_case_error};

const NESTED_CASES: u32 = 6;
const SUBJECT: &str = "build: changes from Codex";
const NESTED_FILE: &str = "inner.txt";
const AGENT_NOTES: &str = "# Rules for this step only\n";
const LINKED_COMMIT: &str = "1111111111111111111111111111111111111111";
const LINK_RECORD_NAME: &str = "link-record";
const LATEST_COMMIT: [&str; 2] = ["rev-parse", "HEAD"];

#[derive(Clone, Copy, Debug)]
enum NestedState {
    WithoutCommit,
    Committed,
    TrackedByTheProject,
}

fn any_nested_state() -> impl Strategy<Value = NestedState> {
    prop_oneof![
        Just(NestedState::WithoutCommit),
        Just(NestedState::Committed),
        Just(NestedState::TrackedByTheProject),
    ]
}

#[derive(Clone, Debug)]
struct Nesting {
    state: NestedState,
    folder_name: String,
    file_name: String,
}

prop_compose! {
    fn any_nesting()(
        state in any_nested_state(),
        folder_name in "[a-z]{1,8}( [a-z]{1,3})?(/[*a-z]{1,4})?",
        file_name in CREATED_FILE_NAMES,
    ) -> Nesting {
        Nesting { state, folder_name, file_name }
    }
}

fn nest_repository(
    worktree: &Path,
    nesting: &Nesting,
    marker: &Path,
) -> TestResult<()> {
    let state = nesting.state;
    let nested = worktree.join(&nesting.folder_name);
    fs::create_dir_all(&nested)?;
    run_git(&nested, &["init", "--quiet"])?;
    fs::write(nested.join(NESTED_FILE), "first\n")?;
    if !matches!(state, NestedState::WithoutCommit) {
        run_git(&nested, &["add", NESTED_FILE])?;
        run_git(&nested, &["commit", "--quiet", "--message", "Inner"])?;
    }
    if matches!(state, NestedState::TrackedByTheProject) {
        run_git(worktree, &["add", &nesting.folder_name])?;
        run_git(worktree, &["commit", "--quiet", "--message", "Nest"])?;
    }

    let program = marker.with_file_name("planted-filter");
    plant_program(&program, marker)?;
    let program_text = program.display().to_string();
    run_git(&nested, &["config", "filter.planted.clean", &program_text])?;
    fs::write(nested.join(".gitattributes"), "* filter=planted\n")?;
    fs::write(nested.join(NESTED_FILE), "other\n")?;
    Ok(())
}

fn link_repository(worktree: &Path, name: &[u8]) -> TestResult<()> {
    let mut record = format!("160000 {LINKED_COMMIT} 0\t").into_bytes();
    record.extend_from_slice(name);
    record.push(0);
    let record_path = worktree.with_file_name(LINK_RECORD_NAME);
    fs::write(&record_path, record)?;

    let output = Command::new("git")
        .args(["update-index", "-z", "--index-info"])
        .current_dir(worktree)
        .stdin(File::open(record_path)?)
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(())
}

struct NestingCheckout {
    repository: CheckedOutRepository,
    marker: PathBuf,
}

impl NestingCheckout {
    fn prepare(nesting: &Nesting) -> TestResult<Self> {
        let repository = check_out_repository(ProjectAgentsFile::Absent)?;
        let worktree = &repository.worktree;
        let marker = worktree.with_file_name("ran-on-the-host");
        nest_repository(worktree, nesting, &marker)?;
        fs::write(worktree.join(&nesting.file_name), CREATED_CONTENT)?;
        Ok(Self { repository, marker })
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NESTED_CASES))]

    #[test]
    fn test_commit_uncommitted_changes_property_nested_repositories_stay_out(
        nesting in any_nesting(),
    ) {
        let checkout =
            NestingCheckout::prepare(&nesting).map_err(to_case_error)?;
        let clone_worktree = &checkout.repository.clone_worktree;
        let committing = commit_uncommitted_changes(clone_worktree, SUBJECT);

        Runtime::new()?.block_on(committing).map_err(to_case_error)?;

        prop_assert!(!checkout.marker.exists());
        let committed = files_in_last_commit(&checkout.repository.worktree)
            .map_err(to_case_error)?;
        let committed_names = Vec::from_iter(committed);
        prop_assert_eq!(committed_names, [nesting.file_name]);
    }

    #[test]
    fn test_read_repository_patch_property_nested_repositories_stay_out(
        nesting in any_nesting(),
    ) {
        let checkout =
            NestingCheckout::prepare(&nesting).map_err(to_case_error)?;
        let clone_worktree = &checkout.repository.clone_worktree;
        let reading = read_repository_patch(clone_worktree);

        let patch =
            Runtime::new()?.block_on(reading).map_err(to_case_error)?;

        prop_assert!(!checkout.marker.exists());
        prop_assert!(patch.contains(&nesting.file_name));
        prop_assert!(!patch.contains("Subproject commit"));
    }

    #[test]
    fn test_list_nested_repositories_property_an_unreadable_name_is_refused(
        name_start in "[a-z]{0,6}",
        unreadable_byte in 0x80..=u8::MAX,
        name_end in "[a-z]{0,6}",
    ) {
        let checkout = check_out_repository(ProjectAgentsFile::Absent)
            .map_err(to_case_error)?;
        let worktree = &checkout.worktree;
        let mut nested_name = name_start.into_bytes();
        nested_name.push(unreadable_byte);
        nested_name.extend_from_slice(name_end.as_bytes());
        link_repository(worktree, &nested_name).map_err(to_case_error)?;
        let commit_before =
            run_git(worktree, &LATEST_COMMIT).map_err(to_case_error)?;
        let clone_worktree = &checkout.clone_worktree;
        let runtime = Runtime::new()?;

        let committing = commit_uncommitted_changes(clone_worktree, SUBJECT);
        let committed = runtime.block_on(committing);
        let patch = runtime.block_on(read_repository_patch(clone_worktree));

        let folder = worktree.display().to_string();
        let refusal = GitError::UnreadableName(folder).to_string();
        let commit_refusal = committed.map_err(|error| error.to_string());
        let patch_refusal = patch.map_err(|error| error.to_string());
        prop_assert_eq!(commit_refusal, Err(refusal.clone()));
        prop_assert_eq!(patch_refusal, Err(refusal));
        let commit_after =
            run_git(worktree, &LATEST_COMMIT).map_err(to_case_error)?;
        prop_assert_eq!(commit_after, commit_before);
    }

    #[test]
    fn test_read_repository_patch_property_a_staged_agents_file_stays_out(
        is_tracked in any::<bool>(),
        file_name in CREATED_FILE_NAMES,
    ) {
        let agents_file = if is_tracked {
            ProjectAgentsFile::Tracked
        } else {
            ProjectAgentsFile::Absent
        };
        let checkout =
            check_out_repository(agents_file).map_err(to_case_error)?;
        let worktree = &checkout.worktree;
        fs::write(worktree.join(AGENTS_FILE_NAME), AGENT_NOTES)?;
        fs::write(worktree.join(&file_name), CREATED_CONTENT)?;
        run_git(worktree, &["add", "--all"]).map_err(to_case_error)?;
        let clone_worktree = &checkout.clone_worktree;
        let runtime = Runtime::new()?;

        let patch = runtime
            .block_on(read_repository_patch(clone_worktree))
            .map_err(to_case_error)?;

        prop_assert!(!patch.contains(AGENTS_FILE_NAME), "{}", patch);
        prop_assert!(patch.contains(&file_name));
        let still_staged =
            run_git(worktree, &["diff", "--cached", "--name-only"])
                .map_err(to_case_error)?;
        prop_assert!(still_staged.contains(AGENTS_FILE_NAME));
    }
}
