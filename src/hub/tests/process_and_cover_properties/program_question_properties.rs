use std::fs;
use std::path::Path;
use std::time::Duration;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::program_questions::{ProgramAnswer, ask_program};
use proptest::prelude::*;
use proptest::sample::select;
use tempfile::TempDir;

use crate::process_and_cover_properties::group_support::{
    READY_LINE, ensure_no_survivors, script_with_members,
};
use crate::process_and_cover_properties::process_support::{
    any_printed_word, shell_command,
};
use crate::process_and_cover_properties::target_folders::fail_with;

const QUESTION_CASES: u32 = 3;
const LONG_LIMIT: Duration = Duration::from_secs(30);
const SHORT_LIMIT: Duration = Duration::from_millis(500);
const READ_THEN_PRINT: &str = "cat; printf '%s' \"$1\"; exit \"$2\"";
const PRINT_LOUDLY: &str =
    "head -c \"$1\" /dev/zero; head -c \"$1\" /dev/zero >&2";
const KEEP_OUTPUT_OPEN: &str = "exec 3>&1 > \"$1\"; ";
const HANG_UP_ANSWERS: [&str; 2] = ["", "trap '' HUP; "];
const MEMBERS_FILE_NAME: &str = "members";
const MOST_MEMBERS: usize = 3;
const MOST_PRINTED_BYTES: usize = 1_000_000;

fn read_member_ids(members_path: &Path) -> Vec<String> {
    let printed_lines = fs::read_to_string(members_path).unwrap_or_default();
    let mut member_ids = Vec::new();
    for line in printed_lines.lines() {
        if line != READY_LINE {
            member_ids.push(line.to_owned());
        }
    }
    member_ids
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(QUESTION_CASES))]

    #[test]
    fn test_ask_program_property_an_answer_in_time_is_given_whole(
        word in any_printed_word(),
        exit_code in 0_u8..3,
    ) {
        let arguments = [word.clone(), exit_code.to_string()];
        let question = shell_command(READ_THEN_PRINT, &arguments);

        let answer = ask_program(&question, LONG_LIMIT)
            .map_err(|problem| fail_with(&problem))?;

        let whole_answer = ProgramAnswer {
            has_succeeded: exit_code == 0,
            printed_text: word,
        };
        prop_assert_eq!(answer, Some(whole_answer));
    }

    #[test]
    fn test_ask_program_property_a_hanging_program_ends_with_its_children(
        member_count in 1..=MOST_MEMBERS,
        hang_up_answer in select(HANG_UP_ANSWERS.to_vec()),
    ) {
        let folder = TempDir::new().map_err(|problem| fail_with(&problem))?;
        let members_path = folder.path().join(MEMBERS_FILE_NAME);
        let members = script_with_members(member_count, hang_up_answer);
        let script = format!("{KEEP_OUTPUT_OPEN}{members}");
        let arguments = [members_path.display().to_string()];

        let answer = ask_program(
            &shell_command(&script, &arguments),
            SHORT_LIMIT,
        )
        .map_err(|problem| fail_with(&problem))?;

        prop_assert_eq!(answer, None);
        ensure_no_survivors(&read_member_ids(&members_path))?;
    }

    #[test]
    fn test_ask_program_property_a_missing_program_is_an_error(
        program_name in "[a-z]{4,12}",
    ) {
        let folder = TempDir::new().map_err(|problem| fail_with(&problem))?;
        let missing_program = folder.path().join(program_name);
        let question = CommandSpecification {
            program: missing_program.display().to_string(),
            ..shell_command(READ_THEN_PRINT, &[])
        };

        prop_assert!(ask_program(&question, LONG_LIMIT).is_err());
    }

    #[test]
    fn test_read_answer_property_a_loud_program_never_blocks(
        printed_length in 1..=MOST_PRINTED_BYTES,
    ) {
        let arguments = [printed_length.to_string()];
        let question = shell_command(PRINT_LOUDLY, &arguments);

        let answer = ask_program(&question, LONG_LIMIT)
            .map_err(|problem| fail_with(&problem))?;

        let answered_length = answer.map(|answer| answer.printed_text.len());
        prop_assert_eq!(answered_length, Some(printed_length));
    }
}
