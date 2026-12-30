use std::fs;
use std::path::PathBuf;
use std::thread::{self, JoinHandle};

use agon_modules::tasks::{WorktreeLifetime, WorktreePlan};
use agon_shared::git::CloneLocks;

use crate::run_task::device::text_and_worktree_properties::cut_off_clones::wait_until_begun;
use crate::support::parallel_creation::{WorkOutcome, create_one};
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, PreparedTask, create_new_task, git,
};

pub const FINISHED_TASK: u128 = 0xdddd_0000_0000_4000_8000_0000_0000_000d;
pub const CUT_OFF_TASK: u128 = 0xeeee_0000_0000_4000_8000_0000_0000_000e;
pub const TRACKED_FILE_NAMES: [&str; 3] =
    ["early.txt", "later.txt", "zebra.txt"];
const ATTRIBUTES_FILE_NAME: &str = ".gitattributes";
const SUBMODULE: &str =
    "160000,1111111111111111111111111111111111111111,library";
const WAITING_FILTER: &str = "filter.wait";
const GATE_NAME: &str = "gate";
const BEGINNING_MARK_NAME: &str = "filling-began";
const STOPPED_WORKTREES_NAME: &str = "stopped-worktrees";
const STOPPED_CACHE_NAME: &str = "stopped-cache";

pub struct TwoTasks {
    pub finished: PreparedTask,
    pub cut_off: WorktreePlan,
}

impl TwoTasks {
    pub fn plan(
        title: &str,
        lifetime: WorktreeLifetime,
        waiting_file: &str,
    ) -> CaseResult<Self> {
        let finished = create_new_task(FINISHED_TASK, title, lifetime, 1)?;
        let origin = &finished.origins[0];
        for name in TRACKED_FILE_NAMES {
            fs::write(origin.join(name), name)?;
        }
        let attributes = format!("{waiting_file} filter=wait\n");
        fs::write(origin.join(ATTRIBUTES_FILE_NAME), attributes)?;
        git(origin, &["add", "--all"])?;
        git(origin, &["update-index", "--add", "--cacheinfo", SUBMODULE])?;
        git(origin, &["commit", "--message", "Add more files"])?;

        let cut_off = finished.plan_sibling(CUT_OFF_TASK, title, lifetime)?;
        Ok(Self { finished, cut_off })
    }

    pub fn plan_and_cut_off_filling(
        title: &str,
        lifetime: WorktreeLifetime,
        waiting_file: &str,
    ) -> CaseResult<Self> {
        let tasks = Self::plan(title, lifetime, waiting_file)?;
        let running_git = RunningGit::begin_to_fill(&tasks)?;
        let folders = &tasks.finished.folders;
        let temporary = folders.temporary.path();
        let stopped_worktrees = temporary.join(STOPPED_WORKTREES_NAME);
        let stopped_cache = temporary.join(STOPPED_CACHE_NAME);

        fs::rename(&folders.worktrees_root, &stopped_worktrees)?;
        fs::rename(&folders.cache_root, &stopped_cache)?;
        running_git.end()?;
        fs::rename(&stopped_worktrees, &folders.worktrees_root)?;
        fs::rename(&stopped_cache, &folders.cache_root)?;
        Ok(tasks)
    }
}

pub struct RunningGit {
    gate: PathBuf,
    filling: JoinHandle<WorkOutcome>,
}

impl RunningGit {
    pub fn begin_to_fill(tasks: &TwoTasks) -> CaseResult<Self> {
        let temporary = tasks.finished.folders.temporary.path();
        let gate = temporary.join(GATE_NAME);
        let beginning_mark = temporary.join(BEGINNING_MARK_NAME);
        fs::write(&gate, "")?;
        let waiting = format!(
            "touch '{}'; while [ -e '{}' ]; do sleep 0.01; done; exit 1",
            beginning_mark.display(),
            gate.display(),
        );
        let clone = &tasks.cut_off.repositories[0].cached_clone;
        let smudge = format!("{WAITING_FILTER}.smudge");
        let required = format!("{WAITING_FILTER}.required");
        git(clone, &["config", &smudge, &waiting])?;
        git(clone, &["config", &required, "true"])?;

        let plan = tasks.cut_off.clone();
        let filling =
            thread::spawn(move || create_one(&plan, &CloneLocks::default()));
        wait_until_begun(|| beginning_mark.exists())?;
        git(clone, &["config", "--remove-section", WAITING_FILTER])?;
        Ok(Self { gate, filling })
    }

    pub fn end(self) -> CaseResult<()> {
        fs::remove_file(self.gate)?;
        let _cut_off_outcome = self.filling.join();
        Ok(())
    }
}
