use std::path::PathBuf;
use std::sync::Arc;

use agon_shared::git::{CloneWorktree, is_git_data};

use super::file_versions::FileVersions;
use crate::agents::{
    AgentSandbox, locate_task_folder_seen_by_agent, relate_to_task_folder,
};
use crate::projects::normalize_file_path;
use crate::tasks::features::run_task::{
    RunWorkspace, SandboxProject, log_sandbox_copy_failure,
};

const WEB_PAGE_ENDINGS: [&str; 2] = ["html", "htm"];

#[derive(Debug)]
pub struct TaskFiles {
    folder_seen_by_agent: String,
    worktrees: Vec<CloneWorktree>,
    pub(crate) versions: FileVersions,
    sandbox_project: Option<Arc<SandboxProject>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TaskFile {
    pub(crate) worktree: CloneWorktree,
    pub(crate) path: String,
    pub(crate) shown_path: String,
}

impl TaskFiles {
    pub(crate) fn of_workspace(
        sandbox: &AgentSandbox,
        workspace: &RunWorkspace,
        sandbox_project: Option<Arc<SandboxProject>>,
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
            sandbox_project,
        }
    }

    pub(crate) fn is_in_sandbox(&self) -> bool {
        self.sandbox_project.is_some()
    }

    pub(crate) async fn bring_back(&self, wanted_files: &[TaskFile]) {
        let Some(project) = &self.sandbox_project else {
            return;
        };
        for file in wanted_files {
            project.name_wanted_file(&file.worktree, &file.path).await;
        }
        if let Err(problem) = project.bring_back().await {
            log_sandbox_copy_failure(&problem);
        }
    }

    pub(crate) fn locate(&self, given_path: &str) -> Option<TaskFile> {
        let path = relate_to_task_folder(
            given_path.trim(),
            &self.folder_seen_by_agent,
        );
        let path = normalize_file_path(&path).ok()?;
        for worktree in &self.worktrees {
            let folder = worktree.folder.file_name()?.to_string_lossy();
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
        self.locate_stored_file().is_some()
    }

    pub(crate) fn locate_web_page(&self) -> Option<PathBuf> {
        self.locate_stored_file().filter(|stored_file| {
            let ending = stored_file.extension().unwrap_or_default();
            WEB_PAGE_ENDINGS
                .iter()
                .any(|page_ending| ending.eq_ignore_ascii_case(page_ending))
        })
    }

    fn locate_stored_file(&self) -> Option<PathBuf> {
        let folder = &self.worktree.folder;
        let worktree = folder.canonicalize().ok()?;
        let stored_file = folder.join(&self.path).canonicalize().ok()?;
        let is_inside = stored_file.starts_with(worktree);
        (is_inside && stored_file.is_file()).then_some(stored_file)
    }

    pub(crate) fn is_missing(&self) -> bool {
        let file = self.worktree.folder.join(&self.path);
        file.symlink_metadata().is_err()
    }
}

fn describe_task_file(
    worktree: CloneWorktree,
    path: &str,
) -> Option<TaskFile> {
    if is_git_data(path) {
        return None;
    }
    let folder_name = worktree.folder.file_name()?;
    let folder = folder_name.to_string_lossy().into_owned();
    Some(TaskFile {
        worktree,
        path: path.to_owned(),
        shown_path: format!("{folder}/{path}"),
    })
}
