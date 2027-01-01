use agon_shared::content::is_hidden_character;

const RESERVED_PLAIN_WORDS: [&str; 9] =
    ["true", "false", "null", "yes", "no", "on", "off", "y", "n"];
const LARGEST_SHORT_ESCAPE: char = '\u{FFFF}';

#[must_use]
pub fn render_yaml_scalar(text: &str) -> String {
    if is_plain_scalar(text) {
        return text.to_owned();
    }
    quote_yaml_text(text)
}

pub(crate) fn render_yaml_list(items: &[String]) -> String {
    let rendered_items: Vec<String> =
        items.iter().map(|item| render_yaml_scalar(item)).collect();
    format!("[{}]", rendered_items.join(", "))
}

fn is_plain_scalar(text: &str) -> bool {
    let starts_with_letter = text
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_lowercase());
    let has_only_plain_characters = text.chars().all(|character| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-'
    });
    let is_reserved = RESERVED_PLAIN_WORDS.contains(&text);
    starts_with_letter && has_only_plain_characters && !is_reserved
}

fn quote_yaml_text(text: &str) -> String {
    let mut quoted = String::from("\"");
    for character in text.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\t' => quoted.push_str("\\t"),
            _ if is_hidden_character(character) => {
                quoted.push_str(&escape_hidden_character(character));
            }
            _ => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

fn escape_hidden_character(character: char) -> String {
    let code_point = u32::from(character);
    if character <= LARGEST_SHORT_ESCAPE {
        return format!("\\u{code_point:04X}");
    }
    format!("\\U{code_point:08X}")
}
