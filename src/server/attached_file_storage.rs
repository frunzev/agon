use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use orchestration_api::server_group::StoredFile;
use orchestration_core::identifiers::{AttachedFileId, WorkspaceId};
use uuid::Uuid;

use crate::error::ServerError;
use crate::persistence::{replace_private_file, storage_error};

const FILES_FOLDER_NAME: &str = "attached-files";
const KEPT_FILE: &str = "a saved file is never replaced";
pub const ATTACHED_FILE_LIFETIME: Duration = Duration::from_hours(30 * 24);

#[derive(Clone, Debug)]
pub struct AttachedFileStorage {
    folder: PathBuf,
}

impl AttachedFileStorage {
    #[must_use]
    pub fn new(data_directory: &Path) -> Self {
        Self {
            folder: data_directory.join(FILES_FOLDER_NAME),
        }
    }

    pub fn save(
        &self,
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
        sealed_contents: &[u8],
    ) -> Result<(), ServerError> {
        let workspace_folder = self.locate_workspace(workspace_id);
        fs::create_dir_all(&workspace_folder).map_err(storage_error)?;
        let path = workspace_folder.join(file_id.0.to_string());
        replace_private_file(&path, sealed_contents).map_err(storage_error)
    }

    pub fn save_new(
        &self,
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
        sealed_contents: &[u8],
    ) -> Result<(), ServerError> {
        match self.read(workspace_id, file_id) {
            Ok(kept_contents) if kept_contents == sealed_contents => Ok(()),
            Ok(_) => Err(ServerError::Conflict(KEPT_FILE.to_owned())),
            Err(ServerError::NotFound(_)) => {
                self.save(workspace_id, file_id, sealed_contents)
            }
            Err(problem) => Err(problem),
        }
    }

    pub fn read(
        &self,
        workspace_id: WorkspaceId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, ServerError> {
        let workspace_folder = self.locate_workspace(workspace_id);
        let path = workspace_folder.join(file_id.0.to_string());
        match fs::read(path) {
            Err(problem) if problem.kind() == ErrorKind::NotFound => {
                Err(ServerError::NotFound("the file"))
            }
            reading => reading.map_err(storage_error),
        }
    }

    pub fn list(&self) -> Result<BTreeSet<StoredFile>, ServerError> {
        let mut stored_files = BTreeSet::new();
        for workspace_folder in list_folder(&self.folder)? {
            let Some(workspace_uuid) = read_uuid_name(&workspace_folder)
            else {
                continue;
            };
            for file in list_folder(&workspace_folder)? {
                let Some(file_uuid) = read_uuid_name(&file) else {
                    continue;
                };
                let metadata = fs::metadata(&file).map_err(storage_error)?;
                stored_files.insert(StoredFile {
                    workspace_id: WorkspaceId(workspace_uuid),
                    file_id: AttachedFileId(file_uuid),
                    size: metadata.len(),
                });
            }
        }
        Ok(stored_files)
    }

    pub fn remove_files_saved_before(
        &self,
        moment: SystemTime,
    ) -> Result<(), ServerError> {
        for workspace_folder in list_folder(&self.folder)? {
            for file in list_folder(&workspace_folder)? {
                let metadata = fs::metadata(&file).map_err(storage_error)?;
                let saved_at = metadata.modified().map_err(storage_error)?;
                if saved_at < moment {
                    fs::remove_file(&file).map_err(storage_error)?;
                }
            }
        }
        Ok(())
    }

    fn locate_workspace(&self, workspace_id: WorkspaceId) -> PathBuf {
        self.folder.join(workspace_id.0.to_string())
    }
}

fn read_uuid_name(path: &Path) -> Option<Uuid> {
    Uuid::parse_str(path.file_name()?.to_str()?).ok()
}

fn list_folder(folder: &Path) -> Result<Vec<PathBuf>, ServerError> {
    let entries = match fs::read_dir(folder) {
        Err(problem) if problem.kind() == ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        listing => listing.map_err(storage_error)?,
    };
    let paths: io::Result<Vec<PathBuf>> =
        entries.map(|entry| Ok(entry?.path())).collect();
    paths.map_err(storage_error)
}
