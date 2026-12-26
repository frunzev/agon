use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use orchestration_core::identifiers::AttachedFileId;
use orchestration_runner::run_executor::RunOutcome;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::assignments::claude_assignment;
use crate::executor_support::{RUN_NUMBER, finish_in_folders};
use crate::fake_agent::{prepare_agent_folders, read_prompt};
use crate::fake_server::FakeServer;
use crate::support::to_case_error;

const PROMPT_NAME: &str = "fix-it";
const FILE_NAME: &str = "notes.txt";
const PERMISSION_TO_READ: &str = "you may read them";

fn run_with_file(
    named_file: u128,
    held_file: u128,
    contents: &[u8],
) -> Result<(String, Option<Vec<u8>>), TestCaseError> {
    let folders = prepare_agent_folders().map_err(to_case_error)?;
    let named_id = Uuid::from_u128(named_file);
    let title = format!("{PROMPT_NAME}\n- {FILE_NAME} (agon-file:{named_id})");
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
}
