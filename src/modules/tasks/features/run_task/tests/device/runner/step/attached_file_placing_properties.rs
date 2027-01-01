use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::sync::Arc;

use agon_modules::tasks::{ATTACHED_FILES_FOLDER, RunOutcome};
use agon_shared::ids::AttachedFileId;
use agon_shared::policies::ApprovalPolicy;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::runner::assignments::claude_assignment;
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::executor_support::{
    RUN_NUMBER, finish_in_folders,
};
use crate::support::runner::fake_agent::{prepare_agent_folders, read_prompt};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::support::to_case_error;

const PROMPT_NAME: &str = "fix-it";
const FILE_NAME: &str = "notes.txt";
const PERMISSION_TO_READ: &str = "you may read them";

struct TaskNamingFile {
    scenario: ClaudeScenario,
    task_folder: PathBuf,
    outside: PathBuf,
}

impl TaskNamingFile {
    fn prepare(file_id: Uuid) -> Result<Self, TestCaseError> {
        let title = format!("{PROMPT_NAME}\n{}", name_file(file_id));
        let policy = ApprovalPolicy::AskBeforeRiskyActions;
        let scenario = ClaudeScenario::in_project(&title, policy)
            .map_err(to_case_error)?;
        Ok(Self {
            task_folder: scenario.task_folder().map_err(to_case_error)?,
            outside: scenario.folders.temporary.path().join("outside"),
            scenario,
        })
    }

    fn run_and_read_prompt(
        &self,
        server: FakeServer,
    ) -> Result<String, TestCaseError> {
        self.scenario.run_on(server).map_err(to_case_error)?;
        read_prompt(&self.scenario.folders, PROMPT_NAME).map_err(to_case_error)
    }
}

fn name_file(file_id: Uuid) -> String {
    format!("- {FILE_NAME} (agon-file:{file_id})")
}

fn run_with_file(
    named_file: u128,
    held_file: u128,
    contents: &[u8],
) -> Result<(String, Option<Vec<u8>>), TestCaseError> {
    let folders = prepare_agent_folders().map_err(to_case_error)?;
    let named_id = Uuid::from_u128(named_file);
    let title = format!("{PROMPT_NAME}\n{}", name_file(named_id));
    let assignment =
        claude_assignment(RUN_NUMBER, &title).map_err(to_case_error)?;
    let held_id = AttachedFileId(Uuid::from_u128(held_file));
    let server =
        FakeServer::with_queue(Vec::new()).holding_file(held_id, contents);

    let outcome = finish_in_folders(&folders, &assignment, &Arc::new(server))?;

    prop_assert_eq!(outcome, RunOutcome::Finished);
    let prompt = read_prompt(&folders, PROMPT_NAME).map_err(to_case_error)?;
    prop_assert!(prompt.contains(PERMISSION_TO_READ), "{prompt}");
    let place = read_place(&prompt)?;
    Ok((place.display().to_string(), fs::read(place).ok()))
}

fn read_place(prompt: &str) -> Result<PathBuf, TestCaseError> {
    let opening = format!("- {FILE_NAME} (");
    let place = prompt
        .lines()
        .find_map(|line| line.strip_prefix(&opening)?.strip_suffix(')'));
    place
        .map(PathBuf::from)
        .ok_or_else(|| TestCaseError::fail(format!("no place in {prompt}")))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(3))]

    #[test]
    fn test_place_attached_files_property_the_agent_gets_the_same_bytes(
        file_number in any::<u128>(),
        contents in vec(any::<u8>(), 0..200),
    ) {
        let (_place, placed) =
            run_with_file(file_number, file_number, &contents)?;

        prop_assert_eq!(placed, Some(contents));
    }

    #[test]
    fn test_place_attached_files_property_a_missing_file_says_why(
        file_number in 1..u128::MAX,
    ) {
        let (place, placed) = run_with_file(file_number, 0, &[])?;

        prop_assert!(place.starts_with("not available: "), "{place}");
        prop_assert_eq!(placed, None);
    }

    #[test]
    fn test_place_attached_files_property_a_file_named_twice_has_one_place(
        file_number in any::<u128>(),
        contents in vec(any::<u8>(), 0..200),
    ) {
        let file_id = Uuid::from_u128(file_number);
        let line = name_file(file_id);
        let title = format!("{PROMPT_NAME}\n{line}\n{line}");
        let policy = ApprovalPolicy::AskBeforeRiskyActions;
        let scenario = ClaudeScenario::in_project(&title, policy)
            .map_err(to_case_error)?;
        let server = FakeServer::with_queue(Vec::new())
            .holding_file(AttachedFileId(file_id), &contents);

        let run = scenario.run_on(server).map_err(to_case_error)?;

        let prompt = read_prompt(&scenario.folders, PROMPT_NAME)
            .map_err(to_case_error)?;
        let place = read_place(&prompt)?;
        let told_place = place.display().to_string();
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert_eq!(prompt.matches(&told_place).count(), 2);
        prop_assert_eq!(fs::read(place)?, contents);
    }

    #[test]
    fn test_place_attached_files_property_nothing_is_written_outside(
        file_number in any::<u128>(),
        contents in vec(any::<u8>(), 0..200),
    ) {
        let file_id = Uuid::from_u128(file_number);
        let task = TaskNamingFile::prepare(file_id)?;
        fs::create_dir_all(&task.task_folder)?;
        fs::create_dir_all(&task.outside)?;
        let files_folder = task.task_folder.join(ATTACHED_FILES_FOLDER);
        symlink(&task.outside, files_folder)?;
        let server = FakeServer::with_queue(Vec::new())
            .holding_file(AttachedFileId(file_id), &contents);

        let prompt = task.run_and_read_prompt(server)?;

        let written = task.outside.join(file_id.to_string()).join(FILE_NAME);
        prop_assert!(prompt.contains("leads out of the task"), "{prompt}");
        prop_assert!(!written.exists());
    }

    #[test]
    fn test_place_attached_files_property_a_late_link_is_never_followed(
        file_number in any::<u128>(),
        contents in vec(any::<u8>(), 0..200),
        private_text in "[a-z]{1,20}",
    ) {
        let file_id = Uuid::from_u128(file_number);
        let task = TaskNamingFile::prepare(file_id)?;
        let files_folder = task.task_folder.join(ATTACHED_FILES_FOLDER);
        let place = files_folder.join(file_id.to_string()).join(FILE_NAME);
        fs::write(&task.outside, &private_text)?;
        let server = FakeServer::with_queue(Vec::new())
            .holding_file(AttachedFileId(file_id), &contents)
            .planting_link_while_read(&place, &task.outside);

        let prompt = task.run_and_read_prompt(server)?;

        prop_assert_eq!(fs::read_to_string(&task.outside)?, private_text);
        prop_assert!(!prompt.contains("not available: "), "{prompt}");
        prop_assert!(!place.is_symlink());
        prop_assert_eq!(fs::read(&place)?, contents);
        let folder = place.parent().unwrap_or(&place);
        prop_assert_eq!(fs::read_dir(folder)?.count(), 1);
    }
}
