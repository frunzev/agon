use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use agon_modules::tasks::WorktreePlan;
use agon_shared::git::CloneLocks;
use proptest::prelude::*;
use proptest::sample::select;

use crate::support::folder_contents::read_folder_contents;
use crate::support::git_support::RunnerFolders;
use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::parallel_creation::create_one;
use crate::support::text_and_worktree_properties::worktree_folders::CaseResult;

const PIPE_PROGRAM: &str = "mkfifo";
const SERVER_REFERENCES: &str = ".git/packed-refs";
const STOPPED_CACHE_NAME: &str = "stopped-cache";
const BEGINNING_LIMIT: Duration = Duration::from_secs(30);
const BEGINNING_CHECK_PAUSE: Duration = Duration::from_millis(10);
const FOLDER_IS_BEGUN: CutOffMoment = CutOffMoment {
    file_name: ".git/HEAD",
    text: "ref:",
};
const SERVER_IS_ASKED: CutOffMoment = CutOffMoment {
    file_name: ".git/config",
    text: "url",
};

#[derive(Clone, Copy, Debug)]
pub struct CutOffMoment {
    file_name: &'static str,
    text: &'static str,
}

struct StalledServer {
    gate: PathBuf,
}

impl StalledServer {
    fn stall(origin: &Path) -> CaseResult<Self> {
        let gate = origin.join(SERVER_REFERENCES);
        let making = Command::new(PIPE_PROGRAM).arg(&gate).status()?;
        if !making.success() {
            return Err(to_case_error("the server was not stalled"));
        }
        Ok(Self { gate })
    }
}

impl Drop for StalledServer {
    fn drop(&mut self) {
        let opened_gate =
            OpenOptions::new().read(true).write(true).open(&self.gate);
        let _removal = fs::remove_file(&self.gate);
        drop(opened_gate);
    }
}

pub fn any_cut_off_moment() -> impl Strategy<Value = CutOffMoment> {
    select(vec![FOLDER_IS_BEGUN, SERVER_IS_ASKED])
}

pub fn cut_off_clone(
    folders: &RunnerFolders,
    plan: &WorktreePlan,
    origin: &Path,
    moment: CutOffMoment,
) -> CaseResult<()> {
    let stalled_server = StalledServer::stall(origin)?;
    let cut_off_plan = plan.clone();
    let creation = thread::spawn(move || {
        create_one(&cut_off_plan, &CloneLocks::default())
    });
    wait_until_begun(|| has_come(&folders.cache_root, moment))?;

    let stopped_cache = folders.temporary.path().join(STOPPED_CACHE_NAME);
    fs::rename(&folders.cache_root, &stopped_cache)?;
    drop(stalled_server);
    let _cut_off_outcome = creation.join();
    fs::rename(&stopped_cache, &folders.cache_root)?;
    Ok(())
}

pub fn wait_until_begun(has_begun: impl Fn() -> bool) -> CaseResult<()> {
    let deadline = Instant::now() + BEGINNING_LIMIT;
    while !has_begun() {
        if Instant::now() > deadline {
            return Err(to_case_error("git did not begin"));
        }
        thread::sleep(BEGINNING_CHECK_PAUSE);
    }
    Ok(())
}

fn has_come(cache_root: &Path, moment: CutOffMoment) -> bool {
    let Ok(contents) = read_folder_contents(cache_root) else {
        return false;
    };
    contents.iter().any(|(name, content)| {
        name.ends_with(moment.file_name)
            && String::from_utf8_lossy(content).contains(moment.text)
    })
}
