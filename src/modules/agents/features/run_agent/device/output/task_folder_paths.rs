const PATH_SEPARATOR: char = '/';
const TASK_FOLDER_ITSELF: &str = ".";
const PARENT_FOLDER: &str = "..";
const CURRENT_FOLDER: &str = ".";
const NAME_PUNCTUATION: [char; 8] = ['-', '_', '.', '~', '+', '@', '%', ','];
const PATH_ENDINGS: [char; 12] = [
    '\'', '"', '`', ';', '&', '|', '(', ')', '<', '>', '\n', '\r',
];

#[derive(Debug, Default)]
struct PathNeeds {
    end: usize,
    needed_depths: Vec<(usize, usize)>,
}

impl PathNeeds {
    fn measure(text: &str, path_start: usize) -> Self {
        let path = &text[path_start..];
        let length = path.find(PATH_ENDINGS).unwrap_or(path.len());
        let mut component_start = path_start;
        let mut components = Vec::new();
        for component in path[..length].split(PATH_SEPARATOR) {
            components.push((component_start, component));
            component_start += component.len() + PATH_SEPARATOR.len_utf8();
        }

        let mut needed_depth: usize = 0;
        let mut needed_depths = Vec::new();
        for (start, component) in components.into_iter().rev() {
            if component == PARENT_FOLDER {
                needed_depth += 1;
            } else if !component.is_empty() && component != CURRENT_FOLDER {
                needed_depth = needed_depth.saturating_sub(1);
            }
            needed_depths.push((start, needed_depth));
        }
        needed_depths.reverse();
        Self {
            end: path_start + length,
            needed_depths,
        }
    }

    fn stays_inside(&self, path_start: usize) -> bool {
        let found = self
            .needed_depths
            .binary_search_by_key(&path_start, |(start, _)| *start);
        found.is_ok_and(|position| self.needed_depths[position].1 == 0)
    }
}

#[must_use]
pub fn relate_to_task_folder(text: &str, task_folder: &str) -> String {
    let folder = task_folder.trim_end_matches(PATH_SEPARATOR);
    if folder.is_empty() {
        return text.to_owned();
    }

    let mut related_text = String::new();
    let mut copied_until = 0;
    let mut path_needs = PathNeeds::default();
    for (folder_start, _) in text.match_indices(folder) {
        let text_before = &text[..folder_start];
        let text_after = &text[folder_start + folder.len()..];
        if folder_start < copied_until
            || !is_whole_folder_name(text_before, text_after)
        {
            continue;
        }

        let path_inside = text_after.trim_start_matches(PATH_SEPARATOR);
        let path_start = text.len() - path_inside.len();
        let has_separator = path_inside.len() < text_after.len();
        let names_a_path_inside = has_separator && starts_a_path(path_inside);
        if names_a_path_inside {
            if path_start >= path_needs.end {
                path_needs = PathNeeds::measure(text, path_start);
            }
            if !path_needs.stays_inside(path_start) {
                continue;
            }
        }

        related_text.push_str(&text[copied_until..folder_start]);
        if !names_a_path_inside {
            related_text.push_str(TASK_FOLDER_ITSELF);
        }
        copied_until = path_start;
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
    PathNeeds::measure(path_inside, 0).stays_inside(0)
}

fn belongs_to_a_path(character: char) -> bool {
    character == PATH_SEPARATOR || continues_a_name(character)
}

fn continues_a_name(character: char) -> bool {
    character.is_alphanumeric() || NAME_PUNCTUATION.contains(&character)
}
