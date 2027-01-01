use std::fs;
use std::io;
use std::mem::take;
use std::path::Path;
use std::sync::Arc;

use agon_shared::git::{CloneWorktree, locate_live_index};
use agon_shared::policies::ProtectedFiles;
use tokio::sync::Mutex;

use super::SandboxCopyError;
use super::project_packing::pack_project;
use super::repository_copy::{LeftOutChange, RepositoryCopy, ReturnedState};
use super::sandbox_knowledge::SandboxKnowledge;
use crate::agents::{AgentSandbox, SandboxEngine, place_in_sandbox};
use crate::projects::HiddenFiles;
use crate::tasks::features::run_task::{
    RunWorkspace, SharedWorkingSteps, name_file_beside_clone,
};

#[derive(Debug)]
pub struct SandboxProject {
    engine: SandboxEngine,
    machine: String,
    working_steps: SharedWorkingSteps,
    copies: Arc<Mutex<ProjectCopies>>,
}

#[derive(Debug)]
struct ProjectCopies {
    repositories: Vec<RepositoryCopy>,
    left_out: Vec<LeftOutChange>,
    is_left: bool,
}

impl SandboxProject {
    pub(crate) async fn send(
        sandbox: &AgentSandbox,
        workspace: &RunWorkspace,
        protected_files: &ProtectedFiles,
    ) -> Result<Option<Self>, SandboxCopyError> {
        let Some(machine) = &sandbox.machine else {
            return Ok(None);
        };
        let mut repositories = Vec::new();
        let _undisturbed = workspace.working_steps.lock().await;
        for checkout in &workspace.checkouts {
            let folder_name = checkout.folder_name();
            let hidden_files =
                HiddenFiles::of_clone(&folder_name, protected_files.clone());
            let worktree = checkout.worktree.clone();
            let index_name = format!("agon-sandbox-{machine}");
            let index = name_file_beside_clone(&worktree, &index_name)?;
            copy_with_its_time(&locate_live_index(&worktree)?, &index)?;
            let default_branch = &checkout.repository.default_branch;
            let branches = [default_branch.as_str(), &workspace.branch];
            let packing =
                pack_project(&worktree, branches, &hidden_files, &index);
            let packed = packing.await?;
            let remote_heads = [&packed.default_head, &packed.pushed_head];
            let remote_heads =
                remote_heads.into_iter().flatten().cloned().collect();
            let copy = RepositoryCopy {
                worktree,
                folder_name,
                branch: workspace.branch.clone(),
                index,
                hidden_files,
                known_state: ReturnedState {
                    head: packed.head.clone(),
                    tree: packed.tree.clone(),
                    snapshot: packed.snapshot.clone(),
                },
                knowledge: SandboxKnowledge::of_listing(&packed.objects),
                remote_heads,
                follows_commits: true,
                named_paths: Vec::new(),
            };
            copy.unpack(&sandbox.engine, machine, default_branch, &packed)
                .await?;
            repositories.push(copy);
        }
        Ok(Some(Self {
            engine: sandbox.engine.clone(),
            machine: machine.clone(),
            working_steps: SharedWorkingSteps::clone(&workspace.working_steps),
            copies: Arc::new(Mutex::new(ProjectCopies {
                repositories,
                left_out: Vec::new(),
                is_left: false,
            })),
        }))
    }

    pub(crate) async fn bring_back(&self) -> Result<(), SandboxCopyError> {
        let engine = self.engine.clone();
        let machine = self.machine.clone();
        let working_steps = SharedWorkingSteps::clone(&self.working_steps);
        let copies = Arc::clone(&self.copies);
        let bringing = tokio::spawn(async move {
            let mut copies = copies.lock().await;
            copies.bring_back(&engine, &machine, &working_steps).await
        });
        bringing.await?
    }

    pub(crate) async fn leave(&self) -> Vec<LeftOutChange> {
        let mut copies = self.copies.lock().await;
        copies.is_left = true;
        take(&mut copies.left_out)
    }

    pub(crate) async fn name_wanted_file(
        &self,
        worktree: &CloneWorktree,
        path: &str,
    ) {
        let mut copies = self.copies.lock().await;
        for copy in &mut copies.repositories {
            let is_new = !copy.named_paths.iter().any(|known| known == path);
            if copy.worktree == *worktree && is_new {
                copy.named_paths.push(path.to_owned());
            }
        }
    }

    pub(crate) async fn place_file(
        &self,
        path: &Path,
        contents: &[u8],
    ) -> Result<(), io::Error> {
        let path = path.display().to_string();
        place_in_sandbox(&self.engine, &self.machine, &path, contents).await
    }
}

impl ProjectCopies {
    async fn bring_back(
        &mut self,
        engine: &SandboxEngine,
        machine: &str,
        working_steps: &SharedWorkingSteps,
    ) -> Result<(), SandboxCopyError> {
        if self.is_left {
            return Ok(());
        }
        for copy in &mut self.repositories {
            let returned = copy.fetch(engine, machine).await?;
            let _undisturbed = working_steps.lock().await;
            self.left_out.extend(copy.take_over(returned).await?);
        }
        Ok(())
    }
}

fn copy_with_its_time(source: &Path, copy: &Path) -> Result<(), io::Error> {
    fs::copy(source, copy)?;
    let changed_at = source.metadata()?.modified()?;
    fs::File::options()
        .write(true)
        .open(copy)?
        .set_modified(changed_at)
}

fn remove_if_present(file: &Path) -> Result<(), io::Error> {
    match fs::remove_file(file) {
        Err(problem) if problem.kind() != io::ErrorKind::NotFound => {
            Err(problem)
        }
        _ => Ok(()),
    }
}

impl Drop for ProjectCopies {
    fn drop(&mut self) {
        for copy in &self.repositories {
            let _kept_index = remove_if_present(&copy.index);
        }
    }
}
