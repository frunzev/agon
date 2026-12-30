use std::fs::{self, Permissions};
use std::ops::RangeInclusive;
use std::os::unix::fs::{PermissionsExt, symlink};

use agon_modules::agents::{
    AGENTS_FILE_NAME, AgentsFileError, merge_agents_markdown,
    write_agents_file,
};
use proptest::prelude::*;

use crate::support::runner::support::{TestResult, to_case_error};
use crate::support::swapped_links::SwappedLink;

const SWAP_CASES: u32 = 4;
const WRITES_WHILE_SWAPPED: usize = 100;
const LOCKED_FILE_MODES: [u32; 2] = [0o000, 0o444];
const READABLE_MODE: u32 = 0o644;
const NON_TEXT_BYTES: RangeInclusive<u8> = 0x80..=0xff;
const RULES: &str = "# Rules\n\n- Never push to main.\n  Ask first.\n";

fn any_rules() -> impl Strategy<Value = String> {
    "[a-zA-Z ]{1,20}".prop_map(|title| format!("# Rules\n\n- {title}.\n"))
}

fn any_project_markdown() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "[a-zA-Z #]{1,40}",
        "[a-zA-Z #]{1,40}\n",
        "[a-zA-Z #]{1,40}\n\n",
    ]
}

#[test]
fn keeps_the_project_file_and_adds_the_rules_under_it() {
    let merged = merge_agents_markdown("# Project\nUse pnpm.\n", RULES);

    let expected = "# Project\nUse pnpm.\n\n# Rules\n\n\
        - Never push to main.\n  Ask first.\n";
    assert_eq!(merged, expected);
}

#[test]
fn refuses_to_write_through_a_linked_file() -> TestResult<()> {
    let worktree = tempfile::tempdir()?;
    let outside = tempfile::tempdir()?;
    let secret = outside.path().join("secret.txt");
    fs::write(&secret, "private key")?;
    symlink(&secret, worktree.path().join(AGENTS_FILE_NAME))?;

    let written = write_agents_file(worktree.path(), RULES);

    assert!(matches!(written, Err(AgentsFileError::NotPlainFile(_))));
    assert_eq!(fs::read_to_string(&secret)?, "private key");
    Ok(())
}

#[test]
fn creates_no_file_when_no_rule_applies() -> TestResult<()> {
    let worktree = tempfile::tempdir()?;

    write_agents_file(worktree.path(), "")?;

    assert!(!worktree.path().join(AGENTS_FILE_NAME).exists());
    Ok(())
}

proptest! {
    #[test]
    fn test_merge_agents_markdown_property_keeps_project_text_first(
        project in any_project_markdown(),
        rules in any_rules(),
    ) {
        let merged = merge_agents_markdown(&project, &rules);

        prop_assert!(merged.starts_with(&project));
        prop_assert!(merged.ends_with(&rules));
        if !project.is_empty() {
            let rules_after_blank_line = format!("\n\n{rules}");
            prop_assert!(merged.ends_with(&rules_after_blank_line));
        }
    }

    #[test]
    fn test_merge_agents_markdown_property_adds_the_rules_only_once(
        project in any_project_markdown(),
        rules in any_rules(),
    ) {
        let merged_once = merge_agents_markdown(&project, &rules);

        let merged_twice = merge_agents_markdown(&merged_once, &rules);

        prop_assert_eq!(merged_twice, merged_once);
    }

    #[test]
    fn test_merge_agents_markdown_property_never_panics_on_any_text(
        project in any::<String>(),
        rules in any::<String>(),
    ) {
        let merged = merge_agents_markdown(&project, &rules);

        prop_assert!(merged.starts_with(&project));
        prop_assert!(merged.ends_with(&rules));
    }

    #[test]
    fn test_write_agents_file_property_names_the_file_it_cannot_reach(
        content in "[a-z ]{0,20}",
        rules in any_rules(),
    ) {
        let folder = tempfile::tempdir().map_err(to_case_error)?;
        let not_a_worktree = folder.path().join("app");
        fs::write(&not_a_worktree, &content)?;

        let written = write_agents_file(&not_a_worktree, &rules);

        let expected_path = not_a_worktree.join(AGENTS_FILE_NAME);
        let names_the_file = matches!(
            &written,
            Err(AgentsFileError::Access { path, .. })
                if *path == expected_path
        );
        prop_assert!(names_the_file, "{written:?}");
        prop_assert_eq!(fs::read_to_string(&not_a_worktree)?, content);
    }

    #[test]
    fn test_write_agents_file_property_reports_a_locked_file(
        project in any_project_markdown(),
        rules in any_rules(),
        locked_mode in prop::sample::select(LOCKED_FILE_MODES.to_vec()),
    ) {
        let worktree = tempfile::tempdir().map_err(to_case_error)?;
        let path = worktree.path().join(AGENTS_FILE_NAME);
        fs::write(&path, &project)?;
        fs::set_permissions(&path, Permissions::from_mode(locked_mode))?;

        let written = write_agents_file(worktree.path(), &rules);

        let is_refused =
            matches!(written, Err(AgentsFileError::Access { .. }));
        prop_assert!(is_refused, "{written:?}");
        fs::set_permissions(&path, Permissions::from_mode(READABLE_MODE))?;
        prop_assert_eq!(fs::read_to_string(&path)?, project);
    }

    #[test]
    fn test_write_agents_file_property_leaves_a_file_that_is_no_text_alone(
        project in any_project_markdown(),
        rules in any_rules(),
        non_text_byte in NON_TEXT_BYTES,
    ) {
        let worktree = tempfile::tempdir().map_err(to_case_error)?;
        let path = worktree.path().join(AGENTS_FILE_NAME);
        let content = [project.as_bytes(), &[non_text_byte]].concat();
        fs::write(&path, &content)?;

        let written = write_agents_file(worktree.path(), &rules);

        let is_refused =
            matches!(written, Err(AgentsFileError::Access { .. }));
        prop_assert!(is_refused, "{written:?}");
        prop_assert_eq!(fs::read(&path)?, content);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SWAP_CASES))]

    #[test]
    fn test_write_agents_file_property_a_swapped_in_link_is_never_followed(
        private_text in "[0-9]{12}",
        rules in any_rules(),
    ) {
        let worktree = tempfile::tempdir().map_err(to_case_error)?;
        let outside = tempfile::tempdir().map_err(to_case_error)?;
        let outside_file = outside.path().join("private.txt");
        fs::write(&outside_file, &private_text)?;
        let place = worktree.path().join(AGENTS_FILE_NAME);
        let swapped = SwappedLink::start(&place, "# Project\n", &outside_file);

        let mut has_copied_private_text = false;
        for _ in 0..WRITES_WHILE_SWAPPED {
            let _is_refused_when_swapped =
                write_agents_file(worktree.path(), &rules);
            let shown = fs::read_to_string(&place).unwrap_or_default();
            has_copied_private_text |=
                shown.contains(&private_text) && shown.contains(&rules);
        }

        swapped.stop()?;
        prop_assert!(!has_copied_private_text);
        prop_assert_eq!(fs::read_to_string(&outside_file)?, private_text);
    }
}
