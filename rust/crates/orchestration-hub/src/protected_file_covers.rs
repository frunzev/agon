use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::protected_paths::is_protected_path;
#[cfg(target_os = "linux")]
use orchestration_core::protected_paths::{ANY_FOLDERS_SEGMENT, PatternPlace};

#[cfg(target_os = "linux")]
use crate::protected_file_expressions::read_naming_patterns;
use crate::workspace_mounts::{
    CONTAINER_WORKSPACE_DIRECTORY, PlaceholderMount, WorkspaceMounts,
};

pub const PLACEHOLDER_FOLDER_NAME: &str = "protected-file-placeholders";
const CONTAINER_HOMES_FOLDER_NAME: &str = "home";
const CONTAINER_USER_NAME: &str = "agent";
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

#[must_use]
pub fn container_home_directory() -> String {
    format!(
        "{AGENT_PATH_SEPARATOR}{CONTAINER_HOMES_FOLDER_NAME}\
         {AGENT_PATH_SEPARATOR}{CONTAINER_USER_NAME}"
    )
}

pub fn cover_protected_files(
    mounts: &WorkspaceMounts,
    protected: &ProtectedFiles,
) -> io::Result<WorkspaceMounts> {
    if protected.patterns.is_empty() {
        return Ok(mounts.clone());
    }
    let home_directory = container_home_directory();
    let protected_entries =
        find_protected_entries(&mounts.task_folder, |path| {
            let agent_path = describe_agent_path(&mounts.task_folder, path);
            is_protected_path(protected, &agent_path, &home_directory)
        })?;
    let covers = cover_entries(&mounts.task_folder, protected_entries)?;
    let mut placeholder_mounts = mounts.placeholder_mounts.clone();
    placeholder_mounts.extend(covers);
    Ok(WorkspaceMounts {
        placeholder_mounts,
        ..mounts.clone()
    })
}

#[cfg(target_os = "linux")]
pub(crate) fn find_covers_in_place(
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

#[cfg(target_os = "linux")]
fn list_rooted_paths(protected: &ProtectedFiles) -> Vec<PathBuf> {
    let mut rooted_paths = Vec::new();
    for pattern in read_naming_patterns(protected) {
        if pattern.place != PatternPlace::FromRoot {
            continue;
        }
        let mut found_paths = vec![PathBuf::from(AGENT_PATH_SEPARATOR)];
        for segment in &pattern.segments {
            // shortcut: files below an "any folders" part are found only in
            // the task folder, until searching the whole disk is worth it.
            if segment == ANY_FOLDERS_SEGMENT {
                found_paths.clear();
            }
            found_paths = list_named_entries(&found_paths, segment);
        }
        rooted_paths.extend(found_paths);
    }
    rooted_paths
}

#[cfg(target_os = "linux")]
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

fn describe_agent_path(task_folder: &Path, path: &Path) -> String {
    let relative = path.strip_prefix(task_folder).unwrap_or(path);
    let mut agent_path = CONTAINER_WORKSPACE_DIRECTORY.to_string();
    for component in relative.components() {
        agent_path.push_str(AGENT_PATH_SEPARATOR);
        agent_path.push_str(&component.as_os_str().to_string_lossy());
    }
    agent_path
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
