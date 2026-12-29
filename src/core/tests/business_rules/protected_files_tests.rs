use agon_shared::policies::ProtectedFiles;
use orchestration_core::protected_files::{
    MAXIMUM_PATTERN_COUNT, MAXIMUM_PATTERN_LENGTH, ProtectedPatternProblem,
    validate_protected_files,
};
use orchestration_core::workspace::Workspace;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::protected_files_strategies::{
    ENV_FILE_NAME, ENV_VARIANTS_PATTERN, folder_name, only_patterns,
};

const FORBIDDEN_CHARACTERS: [char; 5] = ['"', '\'', '\\', '(', ')'];

proptest! {
    #[test]
    fn test_validate_protected_files_property_never_panics_on_any_text(
        patterns in vec(any::<String>(), 0..4),
    ) {
        let protected = ProtectedFiles { patterns };

        let _ = validate_protected_files(&protected);
    }

    #[test]
    fn test_validate_protected_files_property_accepts_plain_patterns(
        names in vec(folder_name(), 1..6),
    ) {
        let mut patterns = Vec::new();
        for name in names {
            let pattern = format!("~/.{name}");
            if !patterns.contains(&pattern) {
                patterns.push(pattern);
            }
        }
        let protected = ProtectedFiles { patterns };

        prop_assert_eq!(validate_protected_files(&protected), Ok(()));
    }

    #[test]
    fn test_validate_protected_files_property_refuses_quotes_and_brackets(
        name in folder_name(),
        position in 0usize..FORBIDDEN_CHARACTERS.len(),
    ) {
        let character = FORBIDDEN_CHARACTERS[position];
        let pattern = format!("{name}{character}");
        let protected = ProtectedFiles { patterns: vec![pattern.clone()] };

        prop_assert_eq!(
            validate_protected_files(&protected),
            Err(ProtectedPatternProblem::ForbiddenCharacter {
                pattern,
                character,
            })
        );
    }

    #[test]
    fn test_validate_protected_files_property_refuses_duplicates(
        name in folder_name(),
    ) {
        let pattern = format!("~/.{name}");
        let protected = ProtectedFiles {
            patterns: vec![pattern.clone(), pattern.clone()],
        };

        prop_assert_eq!(
            validate_protected_files(&protected),
            Err(ProtectedPatternProblem::Duplicate {
                pattern: pattern.clone(),
                earlier_pattern: pattern,
            })
        );
    }

    #[test]
    fn test_validate_protected_files_property_refuses_long_patterns(
        extra in 1usize..20,
    ) {
        let pattern = "a".repeat(MAXIMUM_PATTERN_LENGTH + extra);
        let length = pattern.chars().count();
        let protected = ProtectedFiles { patterns: vec![pattern] };

        prop_assert_eq!(
            validate_protected_files(&protected),
            Err(ProtectedPatternProblem::TooLong { length })
        );
    }

    #[test]
    fn test_protected_files_property_round_trips_through_json(
        names in vec(folder_name(), 0..6),
    ) {
        let protected = ProtectedFiles { patterns: names };
        let text = serde_json::to_string(&protected);
        prop_assert!(text.is_ok());
        let text = text.unwrap_or_default();

        let read_back: Result<ProtectedFiles, _> =
            serde_json::from_str(&text);

        prop_assert_eq!(read_back.ok(), Some(protected));
    }
}

#[test]
fn test_default_protected_files_property_defaults_are_valid() {
    let defaults = ProtectedFiles::default();

    assert_eq!(validate_protected_files(&defaults), Ok(()));
    assert!(defaults.patterns.contains(&ENV_FILE_NAME.to_string()));
    assert!(
        defaults
            .patterns
            .contains(&ENV_VARIANTS_PATTERN.to_string())
    );
    assert!(defaults.patterns.contains(&"~/.ssh".to_string()));
}

#[test]
fn test_default_protected_files_property_defaults_round_trip() {
    let defaults = ProtectedFiles::default();
    let text = serde_json::to_string(&defaults).unwrap_or_default();

    let read_back: Result<ProtectedFiles, _> = serde_json::from_str(&text);

    assert_eq!(read_back.ok(), Some(defaults));
}

#[test]
fn test_workspace_property_saved_without_the_list_reads_the_defaults() {
    let saved = serde_json::json!({
        "id": "00000000-0000-0000-0000-000000000001",
        "name": "acme",
        "app_server_address": "http://127.0.0.1:7070",
    });

    let workspace: Result<Workspace, _> = serde_json::from_value(saved);

    let protected_files = workspace.ok().map(|read| read.protected_files);
    assert_eq!(protected_files, Some(ProtectedFiles::default()));
}

#[test]
fn test_validate_protected_files_property_refuses_patterns_naming_nothing() {
    for pattern in ["~", "/", ".", "~/", "./"] {
        let protected = only_patterns(&[pattern]);
        let expected = ProtectedPatternProblem::NamesNothing {
            pattern: pattern.to_string(),
        };

        assert_eq!(validate_protected_files(&protected), Err(expected));
    }
}

#[test]
fn test_validate_protected_files_property_refuses_parent_folders() {
    let protected = only_patterns(&["~/../secret"]);
    let expected = ProtectedPatternProblem::ParentFolder {
        pattern: "~/../secret".to_string(),
    };

    assert_eq!(validate_protected_files(&protected), Err(expected));
}

#[test]
fn test_validate_protected_files_property_refuses_too_many_patterns() {
    let mut patterns = Vec::new();
    for index in 0..=MAXIMUM_PATTERN_COUNT {
        patterns.push(format!("secret-{index}"));
    }
    let count = patterns.len();
    let protected = ProtectedFiles { patterns };

    assert_eq!(
        validate_protected_files(&protected),
        Err(ProtectedPatternProblem::TooMany { count })
    );
}

#[test]
fn test_validate_protected_files_property_refuses_surrounding_space() {
    let protected = only_patterns(&[" ~/.ssh"]);
    let expected = ProtectedPatternProblem::SurroundingSpace {
        pattern: " ~/.ssh".to_string(),
    };

    assert_eq!(validate_protected_files(&protected), Err(expected));
}
