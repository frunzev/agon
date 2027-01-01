const FOLDER_SEPARATOR: char = '/';
const FOLDER_ITSELF: &str = ".";
const PARENT_FOLDER: &str = "..";
const GIT_FOLDERS: [&str; 2] = [".git", "git~1"];
const IGNORED_NAME_ENDS: [char; 2] = ['.', ' '];
const WINDOWS_SEPARATOR: char = '\\';
const LINK_MODE: &str = "120000";
const REPOSITORY_MODE: &str = "160000";
const FILE_MODES: [&str; 2] = ["100644", "100755"];
const NOTHING_MODE: &str = "000000";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedEntry {
    pub path: String,
    pub old_mode: String,
    pub old_object: String,
    pub new_mode: String,
    pub new_object: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    pub path: String,
    pub mode: String,
    pub object: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryRefusal {
    HiddenFile,
    LinkOutside,
    NestedRepository,
    UnknownKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryFacts<'link> {
    pub is_hidden: bool,
    pub exists_on_computer: bool,
    pub link_target: Option<&'link str>,
}

impl ChangedEntry {
    #[must_use]
    pub fn is_deletion(&self) -> bool {
        self.new_mode == NOTHING_MODE
    }

    #[must_use]
    pub fn is_link(&self) -> bool {
        self.new_mode == LINK_MODE
    }

    #[must_use]
    pub fn is_plain_change(&self) -> bool {
        let modes = [self.old_mode.as_str(), self.new_mode.as_str()];
        modes.iter().all(|mode| FILE_MODES.contains(mode))
    }
}

#[must_use]
pub fn find_refusal(
    entry: &ChangedEntry,
    facts: EntryFacts<'_>,
) -> Option<EntryRefusal> {
    if facts.is_hidden && (facts.exists_on_computer || entry.is_deletion()) {
        return Some(EntryRefusal::HiddenFile);
    }
    if entry.is_deletion() {
        return None;
    }
    if entry.new_mode == REPOSITORY_MODE {
        return Some(EntryRefusal::NestedRepository);
    }
    if entry.is_link() {
        let stays_inside = facts
            .link_target
            .is_some_and(|target| stays_in_project(&entry.path, target));
        return (!stays_inside).then_some(EntryRefusal::LinkOutside);
    }
    let is_file = FILE_MODES.contains(&entry.new_mode.as_str());
    (!is_file).then_some(EntryRefusal::UnknownKind)
}

#[must_use]
pub fn stays_in_project(link_path: &str, target: &str) -> bool {
    let is_rooted =
        target.starts_with(FOLDER_SEPARATOR) || target.contains(':');
    let is_unreadable = target.is_empty()
        || target.contains(WINDOWS_SEPARATOR)
        || target.contains('\0');
    if is_rooted || is_unreadable {
        return false;
    }
    let mut folders: Vec<&str> = link_path.split(FOLDER_SEPARATOR).collect();
    folders.pop();
    let mut has_gone_down = false;
    for segment in target.split(FOLDER_SEPARATOR) {
        match segment {
            "" | FOLDER_ITSELF => {}
            PARENT_FOLDER => {
                if has_gone_down || folders.pop().is_none() {
                    return false;
                }
            }
            name => {
                has_gone_down = true;
                folders.push(name);
            }
        }
    }
    !folders.iter().any(|folder| is_git_folder(folder))
}

fn is_git_folder(name: &str) -> bool {
    let name = name.trim_end_matches(IGNORED_NAME_ENDS);
    GIT_FOLDERS
        .iter()
        .any(|git_folder| name.eq_ignore_ascii_case(git_folder))
}

#[must_use]
pub fn is_object_name(text: &str) -> bool {
    let has_known_length = matches!(text.len(), 40 | 64);
    has_known_length
        && text.chars().all(|character| {
            character.is_ascii_digit() || matches!(character, 'a'..='f')
        })
}

#[must_use]
pub fn read_changed_entries(listing: &str) -> Vec<ChangedEntry> {
    let mut entries = Vec::new();
    let mut fields = listing.split('\0');
    while let (Some(facts), Some(path)) = (fields.next(), fields.next()) {
        let words: Vec<&str> =
            facts.trim_start_matches(':').split(' ').collect();
        let [old_mode, new_mode, old_object, new_object, _status] =
            words.as_slice()
        else {
            continue;
        };
        entries.push(ChangedEntry {
            path: path.to_owned(),
            old_mode: (*old_mode).to_owned(),
            old_object: (*old_object).to_owned(),
            new_mode: (*new_mode).to_owned(),
            new_object: (*new_object).to_owned(),
        });
    }
    entries
}

#[must_use]
pub fn read_tree_entries(listing: &str) -> Vec<TreeEntry> {
    let mut entries = Vec::new();
    for record in listing.split('\0') {
        let Some((facts, path)) = record.split_once('\t') else {
            continue;
        };
        let words: Vec<&str> = facts.split(' ').collect();
        if let [mode, _kind, object] = words.as_slice() {
            entries.push(TreeEntry {
                path: path.to_owned(),
                mode: (*mode).to_owned(),
                object: (*object).to_owned(),
            });
        }
    }
    entries
}
