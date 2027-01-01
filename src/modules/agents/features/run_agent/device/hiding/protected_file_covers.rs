use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use agon_shared::policies::ProtectedFiles;

use super::protected_file_expressions::read_naming_patterns;
use crate::agents::shared::{PlaceholderMount, WorkspaceMounts};
use crate::projects::{ANY_FOLDERS_SEGMENT, PatternPlace, is_protected_path};

const PLACEHOLDER_FOLDER_NAME: &str = "protected-file-placeholders";
const EMPTY_FILE_NAME: &str = "empty-file";
const EMPTY_FOLDER_NAME: &str = "empty-folder";
const AGENT_PATH_SEPARATOR: &str = "/";
const NO_PARENT_FOLDER: &str = "the task folder has no parent folder";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EntryKind {
    File,
    Folder,
}

struct ProtectedEntry {
    path: PathBuf,
    kind: EntryKind,
}

struct Placeholders {
    empty_file: PathBuf,
    empty_folder: PathBuf,
}

pub fn find_covers_in_place(
    mounts: &WorkspaceMounts,
    protected: &ProtectedFiles,
    home: &Path,
) -> io::Result<Vec<PlaceholderMount>> {
    if protected.patterns.is_empty() {
        return Ok(Vec::new());
    }
    let home = home.to_string_lossy();
    let mut protected_entries =
        find_protected_entries(&mounts.task_folder, |path| {
            is_protected_path(protected, &path.to_string_lossy(), &home)
        })?;
    for path in list_rooted_paths(protected) {
        if let Some(kind) = read_entry_kind(&path) {
            protected_entries.push(ProtectedEntry { path, kind });
        }
    }
    cover_entries(&mounts.task_folder, protected_entries)
}

fn cover_entries(
    task_folder: &Path,
    protected_entries: Vec<ProtectedEntry>,
) -> io::Result<Vec<PlaceholderMount>> {
    if protected_entries.is_empty() {
        return Ok(Vec::new());
    }
    let placeholder_folder = locate_placeholder_folder(task_folder)?;
    let placeholders = prepare_placeholders(&placeholder_folder)?;
    let covers_a_folder = protected_entries
        .iter()
        .any(|entry| entry.kind == EntryKind::Folder);
    if covers_a_folder {
        ensure_folder_is_empty(&placeholders.empty_folder)?;
    }
    let mut covers = Vec::new();
    for entry in protected_entries {
        let placeholder = match entry.kind {
            EntryKind::File => placeholders.empty_file.clone(),
            EntryKind::Folder => placeholders.empty_folder.clone(),
        };
        covers.push(PlaceholderMount {
            covered_path: entry.path,
            placeholder,
        });
    }
    Ok(covers)
}

fn find_protected_entries(
    task_folder: &Path,
    is_protected: impl Fn(&Path) -> bool,
) -> io::Result<Vec<ProtectedEntry>> {
    let mut protected_entries = Vec::new();
    let mut folders_to_read = vec![task_folder.to_path_buf()];
    while let Some(folder) = folders_to_read.pop() {
        for directory_entry in fs::read_dir(&folder)? {
            let directory_entry = directory_entry?;
            let path = directory_entry.path();
            if is_protected(&path) {
                if let Some(kind) = read_entry_kind(&path) {
                    protected_entries.push(ProtectedEntry { path, kind });
                }
                continue;
            }
            if directory_entry.file_type()?.is_dir() {
                folders_to_read.push(path);
            }
        }
    }
    protected_entries.sort_by(|first, second| first.path.cmp(&second.path));
    Ok(protected_entries)
}

fn list_rooted_paths(protected: &ProtectedFiles) -> Vec<PathBuf> {
    let mut rooted_paths = Vec::new();
    for pattern in read_naming_patterns(protected) {
        if pattern.place != PatternPlace::FromRoot {
            continue;
        }
        let mut found_paths = vec![PathBuf::from(AGENT_PATH_SEPARATOR)];
        for segment in &pattern.segments {
            if segment == ANY_FOLDERS_SEGMENT {
                found_paths.clear();
            }
            found_paths = list_named_entries(&found_paths, segment);
        }
        rooted_paths.extend(found_paths);
    }
    rooted_paths
}

fn list_named_entries(folders: &[PathBuf], name_glob: &str) -> Vec<PathBuf> {
    let naming = ProtectedFiles {
        patterns: vec![name_glob.to_owned()],
    };
    let mut named_entries = Vec::new();
    for folder in folders {
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if is_protected_path(&naming, &name, AGENT_PATH_SEPARATOR) {
                named_entries.push(entry.path());
            }
        }
    }
    named_entries
}

fn read_entry_kind(path: &Path) -> Option<EntryKind> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.is_dir() {
        return Some(EntryKind::Folder);
    }
    Some(EntryKind::File)
}

fn locate_placeholder_folder(task_folder: &Path) -> io::Result<PathBuf> {
    let parent = task_folder
        .parent()
        .ok_or_else(|| io::Error::other(NO_PARENT_FOLDER))?;
    Ok(parent.join(PLACEHOLDER_FOLDER_NAME))
}

fn prepare_placeholders(
    placeholder_folder: &Path,
) -> io::Result<Placeholders> {
    let empty_folder = placeholder_folder.join(EMPTY_FOLDER_NAME);
    fs::create_dir_all(&empty_folder)?;
    let empty_file = placeholder_folder.join(EMPTY_FILE_NAME);
    File::create(&empty_file)?;
    Ok(Placeholders {
        empty_file,
        empty_folder,
    })
}

fn ensure_folder_is_empty(folder: &Path) -> io::Result<()> {
    let has_entries = fs::read_dir(folder)?.next().is_some();
    if has_entries {
        let problem = format!("{} is not empty", folder.display());
        return Err(io::Error::other(problem));
    }
    Ok(())
}
