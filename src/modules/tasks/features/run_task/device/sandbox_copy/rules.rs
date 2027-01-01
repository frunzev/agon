const FOLDER_SEPARATOR: char = '/';
const FOLDER_ITSELF: &str = ".";
const PARENT_FOLDER: &str = "..";
const GIT_FOLDERS: [&str; 2] = [".git", "git~1"];
const IGNORED_NAME_ENDS: [char; 2] = ['.', ' '];
const WINDOWS_SEPARATOR: char = '\\';
pub(super) const LINK_MODE: &str = "120000";
const NAME_END: char = '\0';
const LINE_END: char = '\n';
const FOLDER_MODE: &str = "040000";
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
pub struct FolderPair {
    pub path: String,
    pub old_tree: String,
    pub new_tree: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FolderChanges {
    pub entries: Vec<ChangedEntry>,
    pub folders: Vec<FolderPair>,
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
    SomethingInTheWay,
    UnknownContents,
    UnknownKind,
    UnreadableName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryFacts<'link> {
    pub is_hidden: bool,
    pub belongs_to_the_person: bool,
    pub has_known_contents: bool,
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
    let is_kept_away = facts.belongs_to_the_person || entry.is_deletion();
    if facts.is_hidden && is_kept_away {
        return Some(EntryRefusal::HiddenFile);
    }
    if entry.is_deletion() {
        return None;
    }
    if entry.new_mode == REPOSITORY_MODE {
        return Some(EntryRefusal::NestedRepository);
    }
    if !facts.has_known_contents {
        return Some(EntryRefusal::UnknownContents);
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
pub fn read_folder_changes(
    listing: &str,
    folders: &[FolderPair],
    empty_tree: &str,
) -> Option<FolderChanges> {
    let mut changes = FolderChanges::default();
    let mut folders = folders.iter();
    let mut folder = None;
    let mut rest = listing;
    while !rest.is_empty() {
        let Some(facts) = rest.strip_prefix(':') else {
            let (_trees, entries) = rest.split_once(LINE_END)?;
            folder = Some(folders.next()?);
            rest = entries;
            continue;
        };
        let (facts, named) = facts.split_once(NAME_END)?;
        let (name, entries) = named.split_once(NAME_END)?;
        let words: Vec<&str> = facts.split(' ').collect();
        let [old_mode, new_mode, old_object, new_object, _status] =
            words.as_slice()
        else {
            return None;
        };
        changes.add(
            format!("{}{name}", folder?.path),
            [old_mode, old_object],
            [new_mode, new_object],
            empty_tree,
        );
        rest = entries;
    }
    folders.next().is_none().then_some(changes)
}

impl FolderChanges {
    fn add(
        &mut self,
        path: String,
        [old_mode, old_object]: [&str; 2],
        [new_mode, new_object]: [&str; 2],
        empty_tree: &str,
    ) {
        let nothing = "0".repeat(empty_tree.len());
        let was_folder = old_mode == FOLDER_MODE;
        let is_folder = new_mode == FOLDER_MODE;
        if was_folder || is_folder {
            let old_tree = if was_folder { old_object } else { empty_tree };
            let new_tree = if is_folder { new_object } else { empty_tree };
            self.folders.push(FolderPair {
                path: format!("{path}{FOLDER_SEPARATOR}"),
                old_tree: old_tree.to_owned(),
                new_tree: new_tree.to_owned(),
            });
        }
        let old_file = if was_folder {
            [NOTHING_MODE, &nothing]
        } else {
            [old_mode, old_object]
        };
        let new_file = if is_folder {
            [NOTHING_MODE, &nothing]
        } else {
            [new_mode, new_object]
        };
        if old_file != new_file {
            self.entries.push(ChangedEntry {
                path,
                old_mode: old_file[0].to_owned(),
                old_object: old_file[1].to_owned(),
                new_mode: new_file[0].to_owned(),
                new_object: new_file[1].to_owned(),
            });
        }
    }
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
