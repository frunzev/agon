const SECRET_OPENINGS: [&str; 7] = [
    "ghp_",
    "gho_",
    "ghu_",
    "ghs_",
    "ghr_",
    "github_pat_",
    "sk-ant-",
];
const FIRST_LETTERS: [char; 2] = ['g', 's'];
const SHORTEST_SECRET_ENDING: usize = 20;
const HIDDEN_ENDING: &str = "••••••••";
const SECRET_CONNECTORS: [char; 3] = ['_', '-', '.'];
const FULL_STOP: char = '.';

#[must_use]
pub fn hide_secrets(text: &str) -> String {
    let mut shown_text = String::new();
    let mut remaining = text;
    while let Some((before, opening, after)) = split_at_opening(remaining) {
        shown_text.push_str(before);
        shown_text.push_str(opening);
        let ending_length = measure_secret_ending(after);
        let is_secret = ending_length >= SHORTEST_SECRET_ENDING;
        if is_secret {
            shown_text.push_str(HIDDEN_ENDING);
        } else {
            shown_text.push_str(&after[..ending_length]);
        }
        remaining = &after[ending_length..];
    }
    shown_text.push_str(remaining);
    shown_text
}

fn split_at_opening(text: &str) -> Option<(&str, &str, &str)> {
    for (start, _) in text.match_indices(FIRST_LETTERS) {
        let (before, from_opening) = text.split_at(start);
        let found = SECRET_OPENINGS
            .iter()
            .find(|opening| from_opening.starts_with(**opening));
        if let Some(opening) = found {
            let (opening, after) = from_opening.split_at(opening.len());
            return Some((before, opening, after));
        }
    }
    None
}

fn measure_secret_ending(text: &str) -> usize {
    let is_outside_secret = |character: char| {
        let is_connector = SECRET_CONNECTORS.contains(&character);
        !character.is_ascii_alphanumeric() && !is_connector
    };
    let end = text.find(is_outside_secret).unwrap_or(text.len());
    text[..end].trim_end_matches(FULL_STOP).len()
}
