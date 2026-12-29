use std::env;
use std::path::Path;

use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::protected_paths::is_protected_path;
use orchestration_core::repository_files::RepositoryEntry;
use orchestration_core::repository_paths::PATH_SEPARATOR;
use orchestration_hub::protected_file_covers::container_home_directory;
use orchestration_hub::slugs::slugify;
use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;

use crate::node_error::NodeError;

#[derive(Clone, Debug)]
pub struct HiddenFiles {
    protected: ProtectedFiles,
    folder_spellings: Vec<String>,
    home_spellings: Vec<String>,
}

impl HiddenFiles {
    pub fn of_folder(
        folder: &Path,
        protected: ProtectedFiles,
    ) -> Result<Self, NodeError> {
        let home = env::home_dir().ok_or(NodeError::NoHomeFolder)?;
        Ok(Self {
            protected,
            folder_spellings: list_spellings(folder)?,
            home_spellings: list_spellings(&home)?,
        })
    }

    #[must_use]
    pub fn of_clone(address: &str, protected: ProtectedFiles) -> Self {
        let name = address.rsplit(PATH_SEPARATOR).next().unwrap_or(address);
        let folder_spellings = [name, &slugify(name)]
            .map(|name| format!("{CONTAINER_WORKSPACE_DIRECTORY}/{name}"))
            .to_vec();
        Self {
            protected,
            folder_spellings,
            home_spellings: vec![container_home_directory()],
        }
    }

    #[must_use]
    pub fn hides(&self, path: &str) -> bool {
        for folder in &self.folder_spellings {
            let full_path = format!("{folder}/{path}");
            for home in &self.home_spellings {
                if is_protected_path(&self.protected, &full_path, home) {
                    return true;
                }
            }
        }
        false
    }

    pub fn require_shown(&self, path: &str) -> Result<(), NodeError> {
        if self.hides(path) {
            return Err(NodeError::HiddenFile(path.to_owned()));
        }
        Ok(())
    }

    #[must_use]
    pub fn keep_shown(
        &self,
        folder: &str,
        entries: Vec<RepositoryEntry>,
    ) -> Vec<RepositoryEntry> {
        let mut shown_entries = Vec::new();
        for entry in entries {
            if !self.hides(&format!("{folder}/{}", entry.name)) {
                shown_entries.push(entry);
            }
        }
        shown_entries
    }
}

fn list_spellings(folder: &Path) -> Result<Vec<String>, NodeError> {
    let real_folder = folder.canonicalize()?;
    Ok(vec![
        folder.to_string_lossy().into_owned(),
        real_folder.to_string_lossy().into_owned(),
    ])
}
