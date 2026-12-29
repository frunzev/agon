use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io;
use std::os::unix::fs::FileTypeExt;
use std::path::{Component, Path, PathBuf};

use crate::guard_profile::{GuardProfile, resolve_if_present};
use crate::local_process_guard::GuardProblem;

const OPENING_OPTIONS: [&str; 10] = [
    "--unshare-net",
    "--unshare-pid",
    "--unshare-ipc",
    "--ro-bind",
    "/",
    "/",
    "--dev",
    "/dev",
    "--proc",
    "/proc",
];
// Sockets in these folders lead out of the sandbox, such as the ones of
// Docker, the desktop session and tmux.
const FOLDERS_WITH_SOCKETS: [&str; 2] = ["/run", "/tmp"];
const HIDING_OPTION: &str = "--tmpfs";
const READING_OPTION: &str = "--ro-bind";
const CHANGING_OPTION: &str = "--bind";
const LINKING_OPTION: &str = "--symlink";
const END_OF_OPTIONS: &str = "--";
const OPEN_SOCKETS_FILE: &str = "/proc/net/unix";
const EMPTY_DEVICE: &str = "/dev/null";
const PATH_COLUMN_START: &str = " /";
const HOOKS_FOLDER_NAME: &str = "hooks";
const DATA_FILE_ENDING: &str = "json";
const EMPTY_DATA: &str = "{}\n";

#[derive(Debug, PartialEq, Eq)]
enum Access {
    Hidden,
    Readable { source: PathBuf },
    Changeable,
    Link { target: PathBuf },
}

#[derive(Debug)]
pub(crate) struct BubblewrapProfile {
    accesses: BTreeMap<PathBuf, Access>,
}

impl BubblewrapProfile {
    pub(crate) fn new() -> Self {
        let mut accesses = BTreeMap::new();
        for folder in FOLDERS_WITH_SOCKETS {
            accesses
                .insert(resolve_if_present(Path::new(folder)), Access::Hidden);
        }
        Self { accesses }
    }

    pub(crate) fn lay_over(&mut self, source: &Path, path: &Path) {
        let source = source.to_path_buf();
        self.accesses
            .insert(path.to_path_buf(), Access::Readable { source });
    }

    pub(crate) fn cover(&mut self, path: &Path, placeholder: &Path) {
        let Ok(covered_path) = path.canonicalize() else {
            return;
        };
        if !self.is_hidden(&covered_path) {
            self.lay_over(placeholder, &covered_path);
        }
    }

    pub(crate) fn cover_open_sockets(&mut self) -> io::Result<()> {
        let open_sockets = fs::read_to_string(OPEN_SOCKETS_FILE)?;
        for line in open_sockets.lines() {
            let Some((_columns, path)) = line.split_once(PATH_COLUMN_START)
            else {
                continue;
            };
            let socket = Path::new("/").join(path);
            if is_socket(&socket) {
                self.cover(&socket, Path::new(EMPTY_DEVICE));
            }
        }
        Ok(())
    }

    pub(crate) fn into_arguments(self) -> Vec<String> {
        let mut arguments: Vec<String> =
            OPENING_OPTIONS.iter().map(ToString::to_string).collect();
        // Folders come before what is inside them, so inner rules stay on top.
        for (path, access) in self.accesses {
            let (option, source) = match access {
                Access::Hidden => (HIDING_OPTION, None),
                Access::Readable { source } => (READING_OPTION, Some(source)),
                Access::Changeable => (CHANGING_OPTION, Some(path.clone())),
                Access::Link { target } => (LINKING_OPTION, Some(target)),
            };
            arguments.push(option.to_owned());
            arguments
                .extend(source.map(|source| source.display().to_string()));
            arguments.push(path.display().to_string());
        }
        arguments.push(END_OF_OPTIONS.to_owned());
        arguments
    }

    fn find_access(&self, path: &Path) -> Option<&Access> {
        path.ancestors()
            .find_map(|ancestor| self.accesses.get(ancestor))
    }

    fn is_hidden(&self, path: &Path) -> bool {
        self.find_access(path) == Some(&Access::Hidden)
    }

    fn is_changeable(&self, path: &Path) -> bool {
        self.find_access(path) == Some(&Access::Changeable)
    }

    fn link_hidden_name(&mut self, path: &Path, target: &Path) {
        // A link under a name with ".." would land on another folder.
        let is_roundabout =
            path.components().any(|part| part == Component::ParentDir);
        if path != target && !is_roundabout && self.is_hidden(path) {
            let target = target.to_path_buf();
            self.accesses
                .insert(path.to_path_buf(), Access::Link { target });
        }
    }
}

impl GuardProfile for BubblewrapProfile {
    fn hide_folder(&mut self, folder: &Path) {
        self.accesses
            .insert(resolve_if_present(folder), Access::Hidden);
    }

    fn allow_reading(&mut self, path: &Path) {
        let Ok(source) = path.canonicalize() else {
            return;
        };
        self.link_hidden_name(path, &source);
        if self.is_hidden(&source) {
            self.lay_over(&source, &source);
        }
    }

    fn allow_changing(&mut self, path: &Path) {
        let Ok(target) = path.canonicalize() else {
            return;
        };
        self.link_hidden_name(path, &target);
        self.accesses.insert(target, Access::Changeable);
    }

    fn allow_changing_files_beginning(&mut self, path: &Path) {
        let beginning = path.file_name().unwrap_or_default();
        let entries = path.parent().map(fs::read_dir);
        for entry in entries.into_iter().flatten().flatten().flatten() {
            if begins_with(&entry.file_name(), beginning) {
                self.allow_changing(&entry.path());
            }
        }
    }

    fn deny_changing(&mut self, path: &Path) -> Result<(), GuardProblem> {
        if !self.is_changeable(path) {
            return Ok(());
        }
        if path.is_symlink() {
            return Err(GuardProblem::DisguisedSettings(path.to_path_buf()));
        }
        // An absent file could be added by the agent, and nothing can be laid
        // over it, so it has to exist before the agent starts.
        if !path.exists() {
            create_empty_settings(path).map_err(|problem| {
                GuardProblem::FolderUnusable {
                    folder: path.display().to_string(),
                    problem,
                }
            })?;
        }
        self.lay_over(path, path);
        Ok(())
    }

    fn keep_in_place(&mut self, folder: &Path) {
        let folder = resolve_if_present(folder);
        if self.is_changeable(&folder) {
            self.accesses.insert(folder, Access::Changeable);
        }
    }
}

fn begins_with(name: &OsStr, beginning: &OsStr) -> bool {
    name.as_encoded_bytes()
        .starts_with(beginning.as_encoded_bytes())
}

fn is_socket(path: &Path) -> bool {
    fs::metadata(path).is_ok_and(|entry| entry.file_type().is_socket())
}

fn create_empty_settings(path: &Path) -> io::Result<()> {
    if path.file_name() == Some(OsStr::new(HOOKS_FOLDER_NAME)) {
        return fs::create_dir(path);
    }
    if path.extension() == Some(OsStr::new(DATA_FILE_ENDING)) {
        return fs::write(path, EMPTY_DATA);
    }
    File::create(path).map(drop)
}
