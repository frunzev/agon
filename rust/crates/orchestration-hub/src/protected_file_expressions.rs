use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::protected_paths::{
    ANY_FOLDERS_SEGMENT, HOME_MARKER, PatternPlace, ProtectedPattern,
    read_protected_pattern,
};

pub(crate) const NAME_CHARACTERS: &str = "A-Za-z0-9._+%~-";
const ANY_FOLDERS: &str = "(.*/)?";
const HOME_PREFIX: &str = "~/";
const ROOT_PREFIX: &str = "/";
const SEPARATOR: &str = "/";
const ALTERNATIVE_SEPARATOR: &str = "|";
const ANY_CHARACTERS: char = '*';
const ONE_CHARACTER: char = '?';
const SPECIAL_CHARACTERS: &str = r".[]{}()*+?|^$\";
const COMMAND_TEXT_DIALECT: ExpressionDialect = ExpressionDialect {
    any_name_characters: r#"[^/"\\]*"#,
    one_name_character: r#"[^/"\\]"#,
    describe_character: describe_text_character,
};

#[derive(Clone, Copy, Debug)]
pub(crate) struct ExpressionDialect {
    pub(crate) any_name_characters: &'static str,
    pub(crate) one_name_character: &'static str,
    pub(crate) describe_character: fn(char) -> String,
}

#[must_use]
pub(crate) fn describe_protected_expression(
    protected: &ProtectedFiles,
) -> Option<String> {
    let mut alternatives = Vec::new();
    for pattern in read_naming_patterns(protected) {
        let expression =
            describe_pattern_expression(&pattern, COMMAND_TEXT_DIALECT);
        alternatives.push(expression);
    }
    if alternatives.is_empty() {
        return None;
    }

    let joined_alternatives = alternatives.join(ALTERNATIVE_SEPARATOR);
    Some(format!(
        "(^|[^{NAME_CHARACTERS}])({joined_alternatives})\
         ([^{NAME_CHARACTERS}]|$)"
    ))
}

pub(crate) fn read_naming_patterns(
    protected: &ProtectedFiles,
) -> Vec<ProtectedPattern> {
    protected
        .patterns
        .iter()
        .map(|pattern| read_protected_pattern(pattern))
        .filter(|pattern| !pattern.segments.is_empty())
        .collect()
}

pub(crate) fn is_character_special(character: char) -> bool {
    SPECIAL_CHARACTERS.contains(character)
}

pub(crate) fn describe_pattern_expression(
    pattern: &ProtectedPattern,
    dialect: ExpressionDialect,
) -> String {
    let prefix = match pattern.place {
        PatternPlace::UnderHome => HOME_PREFIX,
        PatternPlace::FromRoot => ROOT_PREFIX,
        PatternPlace::AtAnyDepth => "",
    };
    let segments = trim_folder_wildcards(pattern);
    if segments.is_empty() {
        return describe_whole_place_expression(pattern.place, dialect);
    }

    let mut expression = prefix.to_string();
    let mut follows_segment = false;
    for segment in segments {
        if segment == ANY_FOLDERS_SEGMENT {
            if follows_segment {
                expression.push_str(SEPARATOR);
            }
            expression.push_str(ANY_FOLDERS);
            follows_segment = false;
            continue;
        }
        if follows_segment {
            expression.push_str(SEPARATOR);
        }
        let described = describe_segment_expression(segment, dialect);
        expression.push_str(&described);
        follows_segment = true;
    }
    expression
}

fn describe_whole_place_expression(
    place: PatternPlace,
    dialect: ExpressionDialect,
) -> String {
    match place {
        PatternPlace::UnderHome => HOME_MARKER.to_string(),
        PatternPlace::FromRoot | PatternPlace::AtAnyDepth => {
            dialect.any_name_characters.to_string()
        }
    }
}

fn trim_folder_wildcards(pattern: &ProtectedPattern) -> &[String] {
    let is_folder_wildcard =
        |segment: &String| segment.as_str() == ANY_FOLDERS_SEGMENT;
    let mut segments = pattern.segments.as_slice();
    while segments.last().is_some_and(is_folder_wildcard) {
        segments = &segments[..segments.len() - 1];
    }
    let floats = pattern.place == PatternPlace::AtAnyDepth;
    while floats && segments.first().is_some_and(is_folder_wildcard) {
        segments = &segments[1..];
    }
    segments
}

fn describe_segment_expression(
    segment: &str,
    dialect: ExpressionDialect,
) -> String {
    let mut expression = String::new();
    for character in segment.chars() {
        if character == ANY_CHARACTERS {
            expression.push_str(dialect.any_name_characters);
        } else if character == ONE_CHARACTER {
            expression.push_str(dialect.one_name_character);
        } else {
            expression.push_str(&(dialect.describe_character)(character));
        }
    }
    expression
}

fn describe_text_character(character: char) -> String {
    if is_character_special(character) {
        return format!("\\{character}");
    }
    character.to_string()
}
