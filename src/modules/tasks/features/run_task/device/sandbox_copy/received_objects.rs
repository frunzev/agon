use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use tokio::io::{AsyncRead, copy};

use super::SandboxCopyError;
use super::plain_git::{LONGEST_ANSWER, PlainGit, finish};
use super::rules::is_object_name;
use super::sandbox_knowledge::SandboxKnowledge;

const OBJECT_FOLDER_VARIABLE: &str = "GIT_OBJECT_DIRECTORY";
const MORE_OBJECTS_VARIABLE: &str = "GIT_ALTERNATE_OBJECT_DIRECTORIES";
const OBJECT_FOLDER_NAME: &str = "objects";
const LARGEST_RETURN: &str = "--max-input-size=2147483648";
const LONGEST_KEPT_IN_MEMORY: &str = "core.bigFileThreshold=32m";
const LARGEST_CONTENTS: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Debug)]
pub(super) struct WaitingRoom {
    folder: PathBuf,
}

impl WaitingRoom {
    pub(super) fn open(folder: PathBuf) -> Result<Self, io::Error> {
        fs::create_dir_all(&folder)?;
        Ok(Self { folder })
    }

    pub(super) async fn take_in(
        &self,
        git: &PlainGit<'_>,
        mut answer: impl AsyncRead + Unpin,
    ) -> Result<PathBuf, io::Error> {
        let storing = ["-c", LONGEST_KEPT_IN_MEMORY, "index-pack", "--stdin"];
        let mut storing = storing.to_vec();
        storing.extend(["--strict", "--threads=1", LARGEST_RETURN]);
        let clone_objects =
            git.worktree.clone_git_folder.join(OBJECT_FOLDER_NAME);
        let mut store = git.prepare(&storing).map_err(io::Error::other)?;
        store
            .env(OBJECT_FOLDER_VARIABLE, &self.folder)
            .env(MORE_OBJECTS_VARIABLE, quote_folder(&clone_objects));
        let mut store = store.spawn()?;
        let mut objects =
            store.stdin.take().ok_or(io::ErrorKind::BrokenPipe)?;
        let copying = async move {
            let copied = copy(&mut answer, &mut objects).await;
            drop(objects);
            copied
        };
        let (copied, ending) = tokio::join!(copying, store.wait_with_output());
        let ending = ending?;
        if !ending.status.success() {
            let reason = String::from_utf8_lossy(&ending.stderr);
            return Err(io::Error::other(reason.trim().to_owned()));
        }
        copied?;
        let printed = String::from_utf8_lossy(&ending.stdout);
        let name = printed.trim().rsplit('\t').next().unwrap_or_default();
        if !is_object_name(name) {
            return Err(io::Error::other("the answer has no objects"));
        }
        Ok(self.folder.join(format!("pack/pack-{name}.pack")))
    }

    pub(super) async fn let_in(
        &self,
        git: &PlainGit<'_>,
        pack: &Path,
        knowledge: &mut SandboxKnowledge,
    ) -> Result<(), SandboxCopyError> {
        let listing = ["cat-file", "--batch-all-objects"];
        let mut listing = listing.to_vec();
        listing.push("--batch-check=%(objectname) %(objectsize)");
        let mut listing = git.prepare(&listing)?;
        listing.env(OBJECT_FOLDER_VARIABLE, &self.folder);
        let listed = finish(&mut listing, &[], LONGEST_ANSWER).await?;
        let mut names = Vec::new();
        let mut total = 0_u64;
        for line in String::from_utf8_lossy(&listed).lines() {
            let (name, size) =
                line.split_once(' ').ok_or(SandboxCopyError::Damaged)?;
            let size: u64 =
                size.parse().map_err(|_| SandboxCopyError::Damaged)?;
            total = total.saturating_add(size);
            names.push(name.to_owned());
        }
        if total > LARGEST_CONTENTS {
            return Err(SandboxCopyError::TooMuch);
        }
        let unpacking = ["-c", LONGEST_KEPT_IN_MEMORY, "unpack-objects", "-q"];
        let mut unpacking = git.prepare(&unpacking)?;
        unpacking.stdin(Stdio::from(fs::File::open(pack)?));
        let unpacked = unpacking.output().await?;
        if !unpacked.status.success() {
            let reason = String::from_utf8_lossy(&unpacked.stderr);
            return Err(io::Error::other(reason.trim().to_owned()).into());
        }
        knowledge.add_objects(names);
        Ok(())
    }
}

impl Drop for WaitingRoom {
    fn drop(&mut self) {
        let _emptied = fs::remove_dir_all(&self.folder);
    }
}

fn quote_folder(folder: &Path) -> OsString {
    let folder = folder.display().to_string();
    let escaped = folder.replace('\\', "\\\\").replace('"', "\\\"");
    OsString::from(format!("\"{escaped}\""))
}
