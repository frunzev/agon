use std::path::PathBuf;

use orchestration_core::repository_paths::normalize_file_path;
use orchestration_hub::task_folder_paths::relate_to_task_folder;
use orchestration_hub::workspace_mounts::{
    is_git_data, locate_task_folder_seen_by_agent,
};

use crate::agent_sandbox::AgentSandbox;
use crate::file_versions::FileVersions;
use crate::run_workspace::RunWorkspace;

#[derive(Debug)]
pub struct TaskFiles {
    folder_seen_by_agent: String,
    worktrees: Vec<PathBuf>,
    pub(crate) versions: FileVersions,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TaskFile {
    pub(crate) worktree: PathBuf,
    pub(crate) path: String,
    pub(crate) shown_path: String,
}

impl TaskFiles {
    pub(crate) fn of_workspace(
        sandbox: &AgentSandbox,
        workspace: &RunWorkspace,
    ) -> Self {
        let seen_folder =
            locate_task_folder_seen_by_agent(sandbox.kind, &workspace.mounts);
        let mut worktrees = Vec::new();
        for checkout in &workspace.checkouts {
            worktrees.push(checkout.worktree.clone());
        }
        Self {
            folder_seen_by_agent: seen_folder.to_string_lossy().into_owned(),
            worktrees,
            versions: FileVersions::default(),
        }
    }

    pub(crate) fn locate(&self, given_path: &str) -> Option<TaskFile> {
        let path = relate_to_task_folder(
            given_path.trim(),
            &self.folder_seen_by_agent,
        );
        let path = normalize_file_path(&path).ok()?;
        for worktree in &self.worktrees {
            let folder = worktree.file_name()?.to_string_lossy();
            let path_inside = path.strip_prefix(&format!("{folder}/"));
            if let Some(path_inside) = path_inside {
                return describe_task_file(worktree.clone(), path_inside);
            }
        }
        let [only_worktree] = self.worktrees.as_slice() else {
            return None;
        };
        describe_task_file(only_worktree.clone(), &path)
    }
}

impl TaskFile {
    pub(crate) fn is_stored_in_worktree(&self) -> bool {
        let worktree = self.worktree.canonicalize();
        let stored_file = self.worktree.join(&self.path).canonicalize();
        let (Ok(worktree), Ok(stored_file)) = (worktree, stored_file) else {
            return false;
        };
        stored_file.starts_with(worktree) && stored_file.is_file()
    }

    pub(crate) fn is_missing(&self) -> bool {
        self.worktree.join(&self.path).symlink_metadata().is_err()
    }
}

fn describe_task_file(worktree: PathBuf, path: &str) -> Option<TaskFile> {
    if is_git_data(path) {
        return None;
    }
    let folder = worktree.file_name()?.to_string_lossy().into_owned();
    Some(TaskFile {
        worktree,
        path: path.to_owned(),
        shown_path: format!("{folder}/{path}"),
    })
}
