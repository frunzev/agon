use std::io;
use std::path::PathBuf;
use std::time::Duration;

use agon_shared::git::CloneWorktree;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::ChildStdout;

use super::SandboxCopyError;
use super::change_applying::{apply_changes, follow_commits};
use super::plain_git::PlainGit;
use super::project_packing::PackedProject;
use super::rules::{EntryRefusal, is_object_name};
use crate::agents::{SandboxEngine, draw_from_engine, feed_engine};
use crate::projects::HiddenFiles;
use crate::tasks::features::run_task::{COMMITTER_EMAIL, COMMITTER_NAME};

const UNPACKING_SCRIPT: &str = include_str!("unpack_project.sh");
const PACKING_SCRIPT: &str = include_str!("pack_changes.sh");
const COPY_LIMIT: Duration = Duration::from_mins(15);
const LONGEST_HEADER: u64 = 256;
const LARGEST_RETURN: &str = "--max-input-size=2147483648";
const LINE_END: &str = "\n";

#[derive(Debug)]
pub(super) struct RepositoryCopy {
    pub(super) worktree: CloneWorktree,
    pub(super) folder_name: String,
    pub(super) branch: String,
    pub(super) index: PathBuf,
    pub(super) hidden_files: HiddenFiles,
    pub(super) known_state: ReturnedState,
    pub(super) follows_commits: bool,
    pub(super) named_paths: Vec<String>,
}

#[derive(Debug)]
pub(super) struct ReturnedState {
    pub(super) head: String,
    pub(super) tree: String,
    pub(super) snapshot: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOutChange {
    pub path: String,
    pub reason: EntryRefusal,
}

#[must_use]
pub fn describe_left_out_change(change: &LeftOutChange) -> String {
    let reason = match change.reason {
        EntryRefusal::HiddenFile => {
            "it is on the list of files agents can't read"
        }
        EntryRefusal::LinkOutside => {
            "it is a link that leads out of the project"
        }
        EntryRefusal::NestedRepository => "it is a repository of its own",
        EntryRefusal::UnknownKind => "it is neither a file nor a link",
    };
    format!("Left {} in the sandbox: {reason}", change.path)
}

fn broken_pipe() -> io::Error {
    io::ErrorKind::BrokenPipe.into()
}

impl RepositoryCopy {
    pub(super) async fn unpack(
        &self,
        engine: &SandboxEngine,
        machine: &str,
        default_branch: &str,
        packed: &PackedProject,
    ) -> Result<(), SandboxCopyError> {
        let git = PlainGit {
            worktree: &self.worktree,
            index: None,
        };
        let packing = ["pack-objects", "--stdout", "--quiet"];
        let mut pack_program = git.prepare(&packing)?.spawn()?;
        let mut wanted_objects =
            pack_program.stdin.take().ok_or_else(broken_pipe)?;
        let pack = pack_program.stdout.take().ok_or_else(broken_pipe)?;

        let cuts_length = packed.cut_commits.len().to_string();
        let hidden_length = packed.hidden_paths.len().to_string();
        let default_head = packed.default_head.as_deref().unwrap_or_default();
        let words = [
            self.folder_name.as_str(),
            &self.branch,
            &packed.head,
            &packed.snapshot,
            default_branch,
            default_head,
            &cuts_length,
            &hidden_length,
            COMMITTER_NAME,
            COMMITTER_EMAIL,
        ];
        let command =
            engine.describe_script(machine, UNPACKING_SCRIPT, &words);
        let mut beginning = packed.cut_commits.clone();
        beginning.extend(&packed.hidden_paths);
        let naming = async move {
            let written = wanted_objects.write_all(&packed.objects).await;
            drop(wanted_objects);
            written
        };
        let feeding = feed_engine(&command, &beginning, pack, COPY_LIMIT);
        let (named, fed) = tokio::join!(naming, feeding);
        let packed_well = pack_program.wait().await?.success();
        fed.map_err(SandboxCopyError::NotSent)?;
        named?;
        if !packed_well {
            return Err(SandboxCopyError::NotPacked);
        }
        Ok(())
    }

    pub(super) async fn take_over(
        &mut self,
        returned: ReturnedState,
    ) -> Result<Vec<LeftOutChange>, SandboxCopyError> {
        let applied = apply_changes(
            &self.worktree,
            &self.index,
            &self.hidden_files,
            &self.known_state.tree,
            &returned.tree,
        )
        .await?;
        if self.follows_commits && returned.head != self.known_state.head {
            self.follows_commits = follow_commits(
                &self.worktree,
                &self.branch,
                &self.known_state.head,
                &returned.head,
            )
            .await?;
        }
        self.known_state = returned;
        let mut left_out = Vec::new();
        for (path, reason) in applied.refused {
            let path = format!("{}/{path}", self.folder_name);
            left_out.push(LeftOutChange { path, reason });
        }
        Ok(left_out)
    }

    pub(super) async fn fetch(
        &self,
        engine: &SandboxEngine,
        machine: &str,
    ) -> Result<ReturnedState, SandboxCopyError> {
        let words = [
            self.folder_name.as_str(),
            &self.known_state.head,
            &self.known_state.tree,
            &self.known_state.snapshot,
        ];
        let command = engine.describe_script(machine, PACKING_SCRIPT, &words);
        let mut named_paths = self.named_paths.join(LINE_END);
        if !named_paths.is_empty() {
            named_paths.push_str(LINE_END);
        }
        let input = named_paths.as_bytes();
        let taking = |answer| self.take_answer(answer);
        let returned = draw_from_engine(&command, input, COPY_LIMIT, taking)
            .await
            .map_err(SandboxCopyError::NotReturned)?;
        self.check(&returned).await?;
        Ok(returned)
    }

    async fn take_answer(
        &self,
        mut answer: BufReader<ChildStdout>,
    ) -> Result<ReturnedState, io::Error> {
        let mut header = String::new();
        let mut limited = (&mut answer).take(LONGEST_HEADER);
        limited.read_line(&mut header).await?;
        let returned = read_header(&header)
            .ok_or_else(|| io::Error::other("the answer has no beginning"))?;
        let is_unchanged = returned.snapshot == self.known_state.snapshot;
        if is_unchanged {
            return Ok(returned);
        }

        let git = PlainGit {
            worktree: &self.worktree,
            index: None,
        };
        let storing = ["unpack-objects", "-q", "--strict", LARGEST_RETURN];
        let mut store_program =
            git.prepare(&storing).map_err(io::Error::other)?.spawn()?;
        let mut objects =
            store_program.stdin.take().ok_or_else(broken_pipe)?;
        let copying = async move {
            let copied = tokio::io::copy(&mut answer, &mut objects).await;
            drop(objects);
            copied
        };
        let (copied, ending) =
            tokio::join!(copying, store_program.wait_with_output());
        let ending = ending?;
        if !ending.status.success() {
            let reason = String::from_utf8_lossy(&ending.stderr);
            return Err(io::Error::other(reason.trim().to_owned()));
        }
        copied?;
        Ok(returned)
    }

    async fn check(
        &self,
        returned: &ReturnedState,
    ) -> Result<(), SandboxCopyError> {
        let git = PlainGit {
            worktree: &self.worktree,
            index: None,
        };
        let ReturnedState {
            head,
            tree,
            snapshot,
        } = returned;
        let tree_of_snapshot = format!("{snapshot}^{{tree}}");
        let found_tree = git.read(&["rev-parse", &tree_of_snapshot]).await?;
        let head_kind = git.read(&["cat-file", "-t", head]).await?;
        if found_tree != *tree || head_kind != "commit" {
            return Err(SandboxCopyError::Damaged);
        }
        Ok(())
    }
}

fn read_header(header: &str) -> Option<ReturnedState> {
    let names: Vec<&str> = header.trim_end().split(' ').collect();
    let [head, tree, snapshot] = names.as_slice() else {
        return None;
    };
    let are_objects = [head, tree, snapshot]
        .iter()
        .all(|name| is_object_name(name));
    are_objects.then(|| ReturnedState {
        head: (*head).to_owned(),
        tree: (*tree).to_owned(),
        snapshot: (*snapshot).to_owned(),
    })
}
