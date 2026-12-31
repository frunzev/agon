use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agon_modules::agents::{
    LocalProcessGuard, WorkspaceMounts, guard_with_seatbelt,
};
use agon_shared::policies::ProtectedFiles;
use agon_shared::processes::CommandSpecification;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::run_agent::device::local_process_guard_properties::guarded_command::GuardedCommand;

pub const PROXY_PORT: u16 = 4100;

#[derive(Debug)]
pub struct GuardedFolders {
    pub _temporary: TempDir,
    pub root: PathBuf,
    pub program: PathBuf,
    pub guard: LocalProcessGuard,
    pub mounts: WorkspaceMounts,
}

impl GuardedFolders {
    pub fn guard_program(
        &self,
        program: &str,
    ) -> Result<GuardedCommand, TestCaseError> {
        let command = command_of(program, &[]);
        let guarded = guard_with_seatbelt(&command, &self.mounts, &self.guard)
            .map_err(to_case_error)?;
        GuardedCommand::parse(&guarded)
            .ok_or_else(|| TestCaseError::fail("the profile is unreadable"))
    }
}

pub fn to_case_error(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

pub fn command_of(
    program: &str,
    arguments: &[String],
) -> CommandSpecification {
    CommandSpecification {
        program: program.to_owned(),
        arguments: arguments.to_vec(),
        environment: BTreeMap::new(),
        working_directory: None,
    }
}

pub fn prepare_folders(
    home_name: &str,
    git_directory_count: usize,
) -> Result<GuardedFolders, io::Error> {
    let temporary = tempfile::tempdir()?;
    let root = temporary.path().canonicalize()?;
    let home = root.join("homes").join(home_name);
    let private_folder = root.join("runner-data");
    let task_folder = root.join("task");
    let program = write_program(&root.join("programs"), "agent")?;
    let mut git_directories = Vec::new();
    for position in 0..git_directory_count {
        git_directories.push(root.join(format!("clone-{position}/.git")));
    }
    for folder in [&home, &private_folder, &task_folder] {
        fs::create_dir_all(folder)?;
    }
    for git_directory in &git_directories {
        fs::create_dir_all(git_directory)?;
    }
    Ok(GuardedFolders {
        _temporary: temporary,
        root,
        program,
        guard: LocalProcessGuard {
            home,
            private_folders: vec![private_folder],
            protected_files: ProtectedFiles {
                patterns: Vec::new(),
            },
            proxy_port: PROXY_PORT,
            proxy_socket: None,
        },
        mounts: WorkspaceMounts {
            project_folders: Vec::new(),
            task_folder,
            git_directories,
            placeholder_mounts: Vec::new(),
            container_mounts: Vec::new(),
        },
    })
}

pub fn write_program(folder: &Path, name: &str) -> Result<PathBuf, io::Error> {
    fs::create_dir_all(folder)?;
    let program = folder.join(name);
    fs::write(&program, "")?;
    Ok(program)
}
