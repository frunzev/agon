use std::path::Path;

use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::protected_paths::{PatternPlace, ProtectedPattern};

use crate::protected_file_expressions::{
    ExpressionDialect, describe_pattern_expression, is_character_special,
    read_naming_patterns,
};

const ANY_NAME_CHARACTER: &str = "[^/]";
const FILE_SYSTEM_START: &str = "^(/private)?";
const SEPARATOR: char = '/';
const NAME_END: &str = "(/|$)";
const PATH_END: &str = "$";
const ANY_CHARACTERS: char = '*';
const WILDCARDS: [char; 2] = [ANY_CHARACTERS, '?'];
const UNQUOTABLE_CHARACTERS: [char; 3] = ['^', '"', '\\'];
const PATH_DIALECT: ExpressionDialect = ExpressionDialect {
    any_name_characters: "[^/]*",
    one_name_character: "[^/][^ -~]*",
    describe_character: describe_path_character,
};

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ProtectedPathExpressions {
    pub(crate) hidden_paths: Vec<String>,
    pub(crate) unmovable_folders: Vec<String>,
}

pub(crate) fn describe_protected_paths(
    protected: &ProtectedFiles,
    task_folder: &Path,
) -> ProtectedPathExpressions {
    let task_folder_start = describe_folder_start(task_folder);
    let mut expressions = ProtectedPathExpressions::default();
    for pattern in read_naming_patterns(protected) {
        let start = match pattern.place {
            PatternPlace::UnderHome => continue,
            PatternPlace::FromRoot => FILE_SYSTEM_START,
            PatternPlace::AtAnyDepth => &task_folder_start,
        };
        let hidden = describe_pattern_expression(&pattern, PATH_DIALECT);
        expressions
            .hidden_paths
            .push(format!("{start}{hidden}{NAME_END}"));
        for leading_folder in list_leading_folders(&pattern) {
            let folder =
                describe_pattern_expression(&leading_folder, PATH_DIALECT);
            expressions
                .unmovable_folders
                .push(format!("{start}{folder}{PATH_END}"));
        }
    }
    expressions
}

#[must_use]
pub fn seatbelt_hides_all(protected: &ProtectedFiles) -> bool {
    read_naming_patterns(protected)
        .iter()
        .filter(|pattern| pattern.place == PatternPlace::UnderHome)
        .flat_map(|pattern| &pattern.segments)
        .all(|segment| !segment.contains(WILDCARDS))
}

fn list_leading_folders(pattern: &ProtectedPattern) -> Vec<ProtectedPattern> {
    let mut leading_folders = Vec::new();
    for segment_count in 1..pattern.segments.len() {
        let segments = pattern.segments[..segment_count].to_vec();
        let folder_name = &segments[segment_count - 1];
        let names_a_folder =
            folder_name.chars().any(|letter| letter != ANY_CHARACTERS);
        if names_a_folder {
            leading_folders.push(ProtectedPattern {
                place: pattern.place,
                segments,
            });
        }
    }
    leading_folders
}

fn describe_folder_start(folder: &Path) -> String {
    let mut start = "^".to_owned();
    for character in folder.display().to_string().chars() {
        let is_plain =
            character == SEPARATOR || !character.is_ascii_punctuation();
        if is_plain {
            start.push(character);
        } else {
            start.push_str(ANY_NAME_CHARACTER);
        }
    }
    format!("{start}/(.*/)?")
}

fn describe_path_character(character: char) -> String {
    if UNQUOTABLE_CHARACTERS.contains(&character) {
        return ANY_NAME_CHARACTER.to_owned();
    }
    if is_character_special(character) {
        return format!("[{character}]");
    }
    if character.is_ascii_alphabetic() {
        let lower = character.to_ascii_lowercase();
        let upper = character.to_ascii_uppercase();
        return format!("[{lower}{upper}]");
    }
    character.to_string()
}
