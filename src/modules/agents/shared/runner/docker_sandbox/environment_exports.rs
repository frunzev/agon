use std::collections::BTreeMap;

use zeroize::Zeroizing;

use super::sandbox_error::SandboxError;

const EXPORT_START: &str = "export ";
const LINE_END: char = '\n';

pub fn describe_exports(
    environment: &BTreeMap<String, String>,
) -> Result<Zeroizing<String>, SandboxError> {
    let mut exports = Zeroizing::new(String::new());
    for (name, value) in environment {
        if !is_variable_name(name) {
            return Err(SandboxError::InvalidVariable(name.clone()));
        }
        exports.push_str(EXPORT_START);
        exports.push_str(name);
        exports.push('=');
        exports.push_str(&shell_words::quote(value));
        exports.push(LINE_END);
    }
    Ok(exports)
}

fn is_variable_name(name: &str) -> bool {
    let starts_with_digit =
        name.starts_with(|first: char| first.is_ascii_digit());
    let has_only_name_characters = name
        .chars()
        .all(|letter| letter == '_' || letter.is_ascii_alphanumeric());
    !name.is_empty() && !starts_with_digit && has_only_name_characters
}
