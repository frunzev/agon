use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use agon_shared::files::{
    is_real_folder, new_file_options, replace_file_atomically,
};
use agon_shared::git::{
    CloneWorktree, GIT_DIRECTORY_NAME, WORKTREE_RECORDS_FOLDER,
};

use super::git_configuration_disguise::disguise_configuration;
use super::protected_file_covers::PLACEHOLDER_FOLDER_NAME;
use crate::agents::shared::{
    CONTAINER_REPOSITORIES_DIRECTORY, CONTAINER_WORKSPACE_DIRECTORY,
    ContainerMount, MountedThing, WorkspaceMounts,
};

const DISGUISES_FOLDER_NAME: &str = "git-disguises";
const CONFIGURATION: &str = "config";
const HOOKS: &str = "hooks";
const LOGS: &str = "logs";
const LAST_FETCH: &str = "FETCH_HEAD";
const NAMED_WORKTREE: &str = "gitdir";
const NO_PARENT_FOLDER: &str = "the task folder has no parent folder";
const NO_NAME: &str = "a folder of the task has no readable name";

struct GitDisguise<'mounts> {
    git_folder: &'mounts Path,
    seen_as: String,
    kept_in: PathBuf,
    mounts: Vec<ContainerMount>,
}

pub fn disguise_git_folders(
    mounts: &WorkspaceMounts,
) -> io::Result<WorkspaceMounts> {
    let disguises_folder = locate_disguises(&mounts.task_folder)?;
    let mut container_mounts = mounts.container_mounts.clone();
    for (index, git_folder) in mounts.git_directories.iter().enumerate() {
        let place = format!("{CONTAINER_REPOSITORIES_DIRECTORY}/{index}");
        let mut disguise = GitDisguise {
            git_folder,
            seen_as: format!("{place}/{GIT_DIRECTORY_NAME}"),
            kept_in: disguises_folder.join(index.to_string()),
            mounts: Vec::new(),
        };
        disguise.show_shared_parts()?;
        for entry in fs::read_dir(&mounts.task_folder)? {
            disguise.show_worktree(&entry?.path())?;
        }
        container_mounts.append(&mut disguise.mounts);
    }
    Ok(WorkspaceMounts {
        container_mounts,
        ..mounts.clone()
    })
}

pub fn forget_disguises(task_folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(locate_disguises(task_folder)?) {
        Err(problem) if problem.kind() != ErrorKind::NotFound => Err(problem),
        _ => Ok(()),
    }
}

impl GitDisguise<'_> {
    fn show_shared_parts(&mut self) -> io::Result<()> {
        let git_folder = self.git_folder.to_path_buf();
        let seen_as = self.seen_as.clone();
        self.mount(MountedThing::Changeable(git_folder), seen_as);
        for hidden_folder in [WORKTREE_RECORDS_FOLDER, LOGS] {
            let seen_as = format!("{}/{hidden_folder}", self.seen_as);
            self.mount(MountedThing::Memory, seen_as);
        }

        let configuration = self.git_folder.join(CONFIGURATION);
        let shown =
            disguise_configuration(&fs::read_to_string(configuration)?);
        let seen_as = format!("{}/{CONFIGURATION}", self.seen_as);
        self.cover(CONFIGURATION, &shown, seen_as)?;
        let hooks = self.git_folder.join(HOOKS);
        let seen_as = format!("{}/{HOOKS}", self.seen_as);
        self.mount(MountedThing::ReadOnly(hooks), seen_as);

        let last_fetch = self.git_folder.join(LAST_FETCH);
        if last_fetch.symlink_metadata().is_err() {
            fs::write(last_fetch, "")?;
        }
        let seen_as = format!("{}/{LAST_FETCH}", self.seen_as);
        self.cover(LAST_FETCH, "", seen_as)
    }

    fn show_worktree(&mut self, folder: &Path) -> io::Result<()> {
        let worktree = CloneWorktree {
            folder: folder.to_path_buf(),
            clone_git_folder: self.git_folder.to_path_buf(),
        };
        let Some(record) = worktree.find_git_folder() else {
            return Ok(());
        };
        if is_real_folder(&folder.join(GIT_DIRECTORY_NAME)) {
            return Ok(());
        }

        let record_name = read_name(&record)?.to_owned();
        let worktree_name = read_name(folder)?;
        let seen_record = format!(
            "{}/{WORKTREE_RECORDS_FOLDER}/{record_name}",
            self.seen_as
        );
        let seen_link = format!(
            "{CONTAINER_WORKSPACE_DIRECTORY}/{worktree_name}/\
             {GIT_DIRECTORY_NAME}"
        );
        self.mount(MountedThing::Changeable(record), seen_record.clone());
        self.mount(MountedThing::Memory, format!("{seen_record}/{LOGS}"));
        self.cover(
            &format!("{record_name}.{NAMED_WORKTREE}"),
            &format!("{seen_link}\n"),
            format!("{seen_record}/{NAMED_WORKTREE}"),
        )?;
        self.cover(
            &format!("{record_name}.{GIT_DIRECTORY_NAME}"),
            &format!("{NAMED_WORKTREE}: {seen_record}\n"),
            seen_link,
        )
    }

    fn mount(&mut self, thing: MountedThing, seen_as: String) {
        self.mounts.push(ContainerMount { thing, seen_as });
    }

    fn cover(
        &mut self,
        name: &str,
        text: &str,
        seen_as: String,
    ) -> io::Result<()> {
        fs::create_dir_all(&self.kept_in)?;
        let disguise = self.kept_in.join(name);
        replace_file_atomically(
            &disguise,
            text.as_bytes(),
            &new_file_options(),
        )?;
        self.mount(MountedThing::ReadOnly(disguise), seen_as);
        Ok(())
    }
}

fn read_name(path: &Path) -> io::Result<&str> {
    path.file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| io::Error::other(NO_NAME))
}

fn locate_disguises(task_folder: &Path) -> io::Result<PathBuf> {
    let parent = task_folder
        .parent()
        .ok_or_else(|| io::Error::other(NO_PARENT_FOLDER))?;
    Ok(parent
        .join(PLACEHOLDER_FOLDER_NAME)
        .join(DISGUISES_FOLDER_NAME)
        .join(read_name(task_folder)?))
}
