use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::workflows::is_hidden_character;

const NOT_SET: &str = "not set";
const NONE: &str = "none";
const YES: &str = "yes";
const NO: &str = "no";
const LABEL_SEPARATOR: &str = ", ";
const LINE_BREAK: char = '\n';

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Fact {
    pub label: String,
    pub text: String,
}

#[must_use]
pub fn describe_facts(
    content: &Value,
    names: &BTreeMap<String, String>,
) -> Vec<Fact> {
    let mut facts = Vec::new();
    collect_facts("", content, names, &mut facts);
    facts
}

fn collect_facts(
    label: &str,
    content: &Value,
    names: &BTreeMap<String, String>,
    facts: &mut Vec<Fact>,
) {
    match content {
        Value::Object(fields) => {
            for (field, value) in fields {
                let field_label = name_part(label, &field.replace('_', " "));
                collect_facts(&field_label, value, names, facts);
            }
        }
        Value::Array(values) if !values.is_empty() => {
            for (position, value) in values.iter().enumerate() {
                let number = position.saturating_add(1);
                let item_label = format!("{label} {number}");
                collect_facts(&item_label, value, names, facts);
            }
        }
        single => facts.push(Fact {
            label: capitalize(label),
            text: describe_value(single, names),
        }),
    }
}

fn name_part(label: &str, part: &str) -> String {
    if label.is_empty() {
        return part.to_owned();
    }
    format!("{label}{LABEL_SEPARATOR}{part}")
}

fn describe_value(value: &Value, names: &BTreeMap<String, String>) -> String {
    match value {
        Value::Null => NOT_SET.to_owned(),
        Value::Bool(true) => YES.to_owned(),
        Value::Bool(false) => NO.to_owned(),
        Value::String(text) => {
            write_out_hidden_characters(names.get(text).unwrap_or(text))
        }
        Value::Array(_) => NONE.to_owned(),
        other => other.to_string(),
    }
}

fn write_out_hidden_characters(text: &str) -> String {
    let mut visible_text = String::new();
    for character in text.chars() {
        if character != LINE_BREAK && is_hidden_character(character) {
            visible_text.extend(character.escape_unicode());
        } else {
            visible_text.push(character);
        }
    }
    visible_text
}

fn capitalize(label: &str) -> String {
    let mut letters = label.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
