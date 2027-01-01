use std::fs;
use std::os::unix::fs::symlink;

use agon_modules::agents::{
    cut_out_left_rules, note_free_of_left_rules, take_out_left_rules,
};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::leftover_changes::{
    AGENTS_FILE_NAME, CheckedOutRepository, PROJECT_AGENTS_NOTES,
    ProjectAgentsFile, check_out_repository,
};
use crate::support::runner::support::{TestResult, to_case_error};

const FOLDER_CASES: u32 = 8;
const LEFT_RULES: &str = "# Rules\n\n- Never push to main.\n  Ask first.\n";

fn any_rules() -> impl Strategy<Value = String> {
    proptest::collection::vec("[a-zA-Z ]{1,20}(\n  [a-z]{1,9})?", 1..4)
        .prop_map(|titles| {
            let mut rules = "# Rules\n\n".to_owned();
            for title in titles {
                rules = format!("{rules}- {title}.\n");
            }
            rules
        })
}

fn any_notes() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "[a-zA-Z]{1,20}\n\n## Rules\n\n- [a-z]{1,9}\n",
        "[a-zA-Z #]{1,40}",
        "[a-zA-Z #]{1,40}\n",
        "[a-zA-Z #]{1,40}\n\n",
    ]
}

fn add_like_an_earlier_version(notes: &str, rules: &str) -> String {
    let separator = match notes {
        "" => "",
        notes if notes.ends_with("\n\n") => "",
        notes if notes.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    format!("{notes}{separator}{rules}")
}

fn take_out(checkout: &CheckedOutRepository) -> TestResult<()> {
    let taking_out = take_out_left_rules(&checkout.clone_worktree);
    Ok(Runtime::new()?.block_on(taking_out)?)
}

fn read_notes(checkout: &CheckedOutRepository) -> TestResult<Option<String>> {
    let path = checkout.worktree.join(AGENTS_FILE_NAME);
    if !path.exists() {
        return Ok(None);
    }
    Ok(Some(fs::read_to_string(path)?))
}

fn notes_of(project_agents_file: ProjectAgentsFile) -> Option<String> {
    (project_agents_file == ProjectAgentsFile::Tracked)
        .then(|| PROJECT_AGENTS_NOTES.to_owned())
}

fn any_agents_file() -> impl Strategy<Value = ProjectAgentsFile> {
    prop_oneof![
        Just(ProjectAgentsFile::Tracked),
        Just(ProjectAgentsFile::Absent),
    ]
}

#[test]
fn a_linked_agents_file_is_left_alone() -> TestResult<()> {
    let checkout = check_out_repository(ProjectAgentsFile::Absent)?;
    let outside = tempfile::tempdir()?;
    let outside_file = outside.path().join("private.txt");
    fs::write(&outside_file, LEFT_RULES)?;
    let path = checkout.worktree.join(AGENTS_FILE_NAME);
    symlink(&outside_file, &path)?;

    take_out(&checkout)?;

    assert_eq!(fs::read_to_string(&outside_file)?, LEFT_RULES);
    assert!(path.is_symlink());
    Ok(())
}

proptest! {
    #[test]
    fn test_cut_out_left_rules_property_gives_the_project_file_back(
        notes in any_notes(),
        rule_lists in proptest::collection::vec(any_rules(), 1..3),
    ) {
        let mut written = notes.clone();
        for rules in &rule_lists {
            written = add_like_an_earlier_version(&written, rules);
        }

        prop_assert_eq!(cut_out_left_rules(&written, &notes), Some(notes));
    }

    #[test]
    fn test_cut_out_left_rules_property_keeps_what_the_agent_wrote(
        notes in any_notes(),
        rules in any_rules(),
        agent_notes in "[A-Z][a-z]{1,20}\n",
    ) {
        let with_rules = add_like_an_earlier_version(&notes, &rules);
        let written = format!("{with_rules}{agent_notes}");

        let kept = cut_out_left_rules(&written, &notes).unwrap_or_default();

        prop_assert!(kept.starts_with(&notes));
        prop_assert!(kept.ends_with(&agent_notes));
        prop_assert!(!kept.contains(&rules));
    }

    #[test]
    fn test_cut_out_left_rules_property_leaves_rules_of_the_project(
        notes in any_notes(),
        own_rules in any_rules(),
        agent_notes in "([A-Z][a-z]{1,20}\n)?",
    ) {
        let committed = add_like_an_earlier_version(&notes, &own_rules);
        let written = format!("{committed}{agent_notes}");

        prop_assert_eq!(cut_out_left_rules(&written, &committed), None);
    }

    #[test]
    fn test_cut_out_left_rules_fuzz_takes_any_text(
        text in any::<String>(),
        rules in any_rules(),
        committed in any::<String>(),
    ) {
        let written = format!("{text}\n{rules}{text}");

        let kept = cut_out_left_rules(&written, &committed);

        prop_assert!(kept.is_none_or(|kept| kept != written));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FOLDER_CASES))]

    #[test]
    fn test_take_out_left_rules_property_cleans_an_older_folder_once(
        agents_file in any_agents_file(),
        rules in any_rules(),
    ) {
        let checkout =
            check_out_repository(agents_file).map_err(to_case_error)?;
        let path = checkout.worktree.join(AGENTS_FILE_NAME);
        let project_notes = notes_of(agents_file);
        let written = add_like_an_earlier_version(
            project_notes.as_deref().unwrap_or_default(),
            &rules,
        );
        fs::write(&path, &written)?;

        take_out(&checkout).map_err(to_case_error)?;
        let cleaned = read_notes(&checkout).map_err(to_case_error)?;
        fs::write(&path, &written)?;
        take_out(&checkout).map_err(to_case_error)?;
        let written_by_agent = read_notes(&checkout).map_err(to_case_error)?;

        prop_assert_eq!(cleaned, project_notes);
        prop_assert_eq!(written_by_agent, Some(written));
    }

    #[test]
    fn test_take_out_left_rules_property_a_new_folder_has_none(
        agents_file in any_agents_file(),
        rules in any_rules(),
    ) {
        let checkout =
            check_out_repository(agents_file).map_err(to_case_error)?;
        note_free_of_left_rules(&checkout.clone_worktree)
            .map_err(to_case_error)?;
        fs::write(checkout.worktree.join(AGENTS_FILE_NAME), &rules)?;

        take_out(&checkout).map_err(to_case_error)?;

        let kept = read_notes(&checkout).map_err(to_case_error)?;
        prop_assert_eq!(kept, Some(rules));
    }

    #[test]
    fn test_take_out_left_rules_property_leaves_what_is_no_text_alone(
        no_text_byte in 0x80..=0xff_u8,
    ) {
        let checkout = check_out_repository(ProjectAgentsFile::Absent)
            .map_err(to_case_error)?;
        let path = checkout.worktree.join(AGENTS_FILE_NAME);
        let content = [LEFT_RULES.as_bytes(), &[no_text_byte]].concat();
        fs::write(&path, &content)?;

        take_out(&checkout).map_err(to_case_error)?;

        prop_assert_eq!(fs::read(&path)?, content);
    }
}
