const PATH_SEPARATOR: char = '/';
const TASK_FOLDER_ITSELF: &str = ".";
const PARENT_FOLDER: &str = "..";
const CURRENT_FOLDER: &str = ".";
const NAME_PUNCTUATION: [char; 8] = ['-', '_', '.', '~', '+', '@', '%', ','];
const PATH_ENDINGS: [char; 12] = [
    '\'', '"', '`', ';', '&', '|', '(', ')', '<', '>', '\n', '\r',
];

#[must_use]
pub fn relate_to_task_folder(text: &str, task_folder: &str) -> String {
    let folder = task_folder.trim_end_matches(PATH_SEPARATOR);
    if folder.is_empty() {
        return text.to_owned();
    }

    let mut related_text = String::new();
    let mut copied_until = 0;
    for (folder_start, _) in text.match_indices(folder) {
        let text_before = &text[..folder_start];
        let text_after = &text[folder_start + folder.len()..];
        let path_inside = text_after.trim_start_matches(PATH_SEPARATOR);
        let has_separator = path_inside.len() < text_after.len();
        let names_a_path_inside = has_separator && starts_a_path(path_inside);
        let is_task_folder = folder_start >= copied_until
            && is_whole_folder_name(text_before, text_after)
            && (!names_a_path_inside || stays_inside_the_folder(path_inside));
        if !is_task_folder {
            continue;
        }

        related_text.push_str(&text[copied_until..folder_start]);
        if !names_a_path_inside {
            related_text.push_str(TASK_FOLDER_ITSELF);
        }
        copied_until = text.len() - path_inside.len();
    }
    related_text.push_str(&text[copied_until..]);
    related_text
}

#[must_use]
pub(crate) fn relate_path_to_task_folder(
    path: &str,
    task_folder: &str,
) -> String {
    let folder = task_folder.trim_end_matches(PATH_SEPARATOR);
    let Some(path_after) = path.strip_prefix(folder) else {
        return path.to_owned();
    };
    let path_inside = path_after.trim_start_matches(PATH_SEPARATOR);
    let is_other_folder =
        !path_after.is_empty() && path_inside.len() == path_after.len();
    if folder.is_empty()
        || is_other_folder
        || !stays_inside_the_folder(path_inside)
    {
        return path.to_owned();
    }
    if path_inside.is_empty() {
        return TASK_FOLDER_ITSELF.to_owned();
    }
    path_inside.to_owned()
}

fn is_whole_folder_name(text_before: &str, text_after: &str) -> bool {
    let previous_character = text_before.chars().next_back();
    let next_character = text_after.chars().next();
    !previous_character.is_some_and(belongs_to_a_path)
        && !next_character.is_some_and(continues_a_name)
}

fn starts_a_path(path_inside: &str) -> bool {
    let first_character = path_inside.chars().next();
    first_character.is_some_and(|character| {
        !character.is_whitespace() && !PATH_ENDINGS.contains(&character)
    })
}

fn stays_inside_the_folder(path_inside: &str) -> bool {
    let path_end = path_inside.find(PATH_ENDINGS).unwrap_or(path_inside.len());
    let mut depth: usize = 0;
    for component in path_inside[..path_end].split(PATH_SEPARATOR) {
        if component == PARENT_FOLDER {
            let Some(shallower_depth) = depth.checked_sub(1) else {
                return false;
            };
            depth = shallower_depth;
        } else if !component.is_empty() && component != CURRENT_FOLDER {
            depth += 1;
        }
    }
    true
}

fn belongs_to_a_path(character: char) -> bool {
    character == PATH_SEPARATOR || continues_a_name(character)
}

fn continues_a_name(character: char) -> bool {
    character.is_alphanumeric() || NAME_PUNCTUATION.contains(&character)
}
