use std::path::{Path, PathBuf};

use orchestration_core::identifiers::DeviceId;
use orchestration_core::local_folders::{
    is_local_address, parse_local_address,
};
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::repository_files::RepositoryBranches;
use orchestration_hub::cached_clones::cached_clone_folder;
use orchestration_hub::repository_reading::{
    RepositoryReadError, RepositoryReader,
};

use super::hidden_files::HiddenFiles;
use crate::live_link_messages::{FileAnswer, FileRequest};
use crate::node_error::NodeError;

#[derive(Debug)]
struct OwnFolder {
    path: PathBuf,
    hidden_files: HiddenFiles,
}

#[derive(Debug)]
pub struct RepositoryCopies {
    cached_clone: PathBuf,
    own_folder: Option<OwnFolder>,
}

impl RepositoryCopies {
    #[must_use]
    pub fn cached_only(cache_root: &Path, address: &str) -> Self {
        Self {
            cached_clone: cached_clone_folder(cache_root, address),
            own_folder: None,
        }
    }

    pub fn with_own_folder(
        cache_root: &Path,
        address: &str,
        folder: PathBuf,
        protected: ProtectedFiles,
    ) -> Result<Self, NodeError> {
        let own_folder = OwnFolder {
            hidden_files: HiddenFiles::of_folder(&folder, protected)?,
            path: folder,
        };
        Ok(Self {
            cached_clone: cached_clone_folder(cache_root, address),
            own_folder: Some(own_folder),
        })
    }

    pub fn answer(
        &self,
        request: FileRequest,
    ) -> Result<FileAnswer, NodeError> {
        let answer = match request {
            FileRequest::ListBranches { .. } => FileAnswer::Branches {
                branches: self.list_branches()?,
            },
            FileRequest::ListFolder { branch, folder, .. } => {
                self.require_shown(&folder)?;
                let reader = self.open_branch_copy(&branch)?;
                let entries = reader.list_folder(&branch, &folder)?;
                let entries = match &self.own_folder {
                    Some(own_folder) => {
                        own_folder.hidden_files.keep_shown(&folder, entries)
                    }
                    None => entries,
                };
                FileAnswer::Folder { entries }
            }
            FileRequest::ReadFile { branch, path, .. } => {
                self.require_shown(&path)?;
                let reader = self.open_branch_copy(&branch)?;
                FileAnswer::File {
                    file: reader.read_file(&branch, &path)?,
                }
            }
        };
        Ok(answer)
    }

    fn require_shown(&self, path: &str) -> Result<(), NodeError> {
        match &self.own_folder {
            Some(own_folder) => own_folder.hidden_files.require_shown(path),
            None => Ok(()),
        }
    }

    fn list_branches(&self) -> Result<RepositoryBranches, NodeError> {
        let Some(own_reader) = self.open_own_folder()? else {
            let cached_reader = RepositoryReader::open(&self.cached_clone)?;
            return Ok(cached_reader.list_branches()?);
        };
        let mut branches = own_reader.list_branches()?;
        for task_branch in self.list_cached_task_branches()? {
            if !branches.task_branches.contains(&task_branch) {
                branches.task_branches.push(task_branch);
            }
        }
        Ok(branches)
    }

    fn open_branch_copy(
        &self,
        branch: &str,
    ) -> Result<RepositoryReader, NodeError> {
        let cached_task_branches = self.list_cached_task_branches()?;
        let is_cached_task_branch =
            cached_task_branches.iter().any(|cached| cached == branch);
        if !is_cached_task_branch
            && let Some(own_reader) = self.open_own_folder()?
        {
            return Ok(own_reader);
        }
        Ok(RepositoryReader::open(&self.cached_clone)?)
    }

    fn open_own_folder(&self) -> Result<Option<RepositoryReader>, NodeError> {
        let Some(own_folder) = &self.own_folder else {
            return Ok(None);
        };
        find_reader(RepositoryReader::open_own_folder(&own_folder.path))
    }

    fn list_cached_task_branches(&self) -> Result<Vec<String>, NodeError> {
        let opened = RepositoryReader::open(&self.cached_clone);
        let Some(cached_reader) = find_reader(opened)? else {
            return Ok(Vec::new());
        };
        Ok(cached_reader.list_branches()?.task_branches)
    }
}

pub(crate) fn find_own_folder(
    device_id: &DeviceId,
    address: &str,
) -> Result<Option<PathBuf>, NodeError> {
    if !is_local_address(address) {
        return Ok(None);
    }
    let folder = parse_local_address(address)?;
    if folder.device_id != *device_id {
        return Ok(None);
    }
    Ok(Some(PathBuf::from(folder.path)))
}

fn find_reader(
    opened: Result<RepositoryReader, RepositoryReadError>,
) -> Result<Option<RepositoryReader>, NodeError> {
    match opened {
        Ok(reader) => Ok(Some(reader)),
        Err(RepositoryReadError::NoCopy) => Ok(None),
        Err(problem) => Err(problem.into()),
    }
}

impl From<RepositoryReadError> for NodeError {
    fn from(problem: RepositoryReadError) -> Self {
        Self::RepositoryRead(problem.to_string())
    }
}
