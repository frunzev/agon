use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::Path;

use super::SandboxCopyError;
use super::copy_staging::{describe_entry, read_names};
use super::plain_git::PlainGit;
use super::rules::{LINK_MODE, TreeEntry};

const MOST_BYTES_WRITTEN: u64 = 4 * 1024 * 1024 * 1024;
const NAME_END: char = '\0';
const LINE_END: char = '\n';

#[derive(Debug, Default)]
pub(super) struct WrittenFiles {
    pub(super) versions: Vec<TreeEntry>,
    pub(super) in_the_way: Vec<String>,
}

#[derive(Debug, Default)]
pub(super) struct WantedFiles {
    pub(super) removals: Vec<String>,
    pub(super) versions: Vec<TreeEntry>,
}

pub(super) async fn write_files(
    git: &PlainGit<'_>,
    wanted: WantedFiles,
) -> Result<WrittenFiles, SandboxCopyError> {
    ensure_room(git, &wanted.versions).await?;
    let listed = git.run(&["ls-files", "-z"], &[]).await?;
    let tracked: BTreeSet<String> = read_names(&listed).into_iter().collect();
    let mut removed_names = String::new();
    for path in &wanted.removals {
        remove_tracked_file(&git.worktree.folder, path)?;
        removed_names.push_str(path);
        removed_names.push(NAME_END);
    }
    let removing = ["update-index", "-z", "--force-remove", "--stdin"];
    git.run(&removing, removed_names.as_bytes()).await?;

    let mut written = WrittenFiles::default();
    let is_link = |version: &TreeEntry| version.mode == LINK_MODE;
    let (links, files) = wanted.versions.into_iter().partition(is_link);
    for versions in [files, links] {
        write_versions(git, versions, &tracked, &mut written).await?;
    }
    Ok(written)
}

async fn ensure_room(
    git: &PlainGit<'_>,
    versions: &[TreeEntry],
) -> Result<(), SandboxCopyError> {
    let mut objects = String::new();
    for version in versions {
        objects.push_str(&version.object);
        objects.push(LINE_END);
    }
    let asking = ["cat-file", "--batch-check=%(objectsize)"];
    let sizes = git.run(&asking, objects.as_bytes()).await?;
    let mut total = 0_u64;
    for size in String::from_utf8_lossy(&sizes).lines() {
        let size = size.parse().map_err(|_| SandboxCopyError::Damaged)?;
        total = total.saturating_add(size);
    }
    if total > MOST_BYTES_WRITTEN {
        return Err(SandboxCopyError::TooMuch);
    }
    Ok(())
}

async fn write_versions(
    git: &PlainGit<'_>,
    versions: Vec<TreeEntry>,
    tracked: &BTreeSet<String>,
    written: &mut WrittenFiles,
) -> Result<(), SandboxCopyError> {
    let folder = &git.worktree.folder;
    let mut entries = String::new();
    let mut names = String::new();
    for version in versions {
        let is_tracked = tracked.contains(&version.path);
        if is_blocked(folder, &version.path, is_tracked)? {
            written.in_the_way.push(version.path);
            continue;
        }
        entries.push_str(&describe_entry(&version));
        names.push_str(&version.path);
        names.push(NAME_END);
        written.versions.push(version);
    }
    let adding = ["update-index", "-z", "--index-info"];
    git.run(&adding, entries.as_bytes()).await?;
    let writing = ["checkout-index", "--force", "--index", "-z", "--stdin"];
    git.run(&writing, names.as_bytes()).await?;
    Ok(())
}

fn is_blocked(
    folder: &Path,
    path: &str,
    is_tracked: bool,
) -> Result<bool, io::Error> {
    if !has_real_folders(folder, path)? {
        return Ok(true);
    }
    let file = folder.join(path);
    let Some(facts) = look_at(&file)? else {
        return Ok(false);
    };
    if facts.is_dir() {
        let is_empty = fs::read_dir(&file)?.next().is_none();
        return Ok(!is_empty);
    }
    Ok(!is_tracked)
}

fn remove_tracked_file(folder: &Path, path: &str) -> Result<(), io::Error> {
    if !has_real_folders(folder, path)? {
        return Ok(());
    }
    let file = folder.join(path);
    let is_file = look_at(&file)?.is_some_and(|facts| !facts.is_dir());
    if !is_file {
        return Ok(());
    }
    fs::remove_file(&file)?;
    for parent in Path::new(path).ancestors().skip(1) {
        let is_project = parent.as_os_str().is_empty();
        if is_project || fs::remove_dir(folder.join(parent)).is_err() {
            break;
        }
    }
    Ok(())
}

fn has_real_folders(folder: &Path, path: &str) -> Result<bool, io::Error> {
    for parent in Path::new(path).ancestors().skip(1) {
        let parent = folder.join(parent);
        let is_in_the_way =
            look_at(&parent)?.is_some_and(|facts| !facts.is_dir());
        if is_in_the_way {
            return Ok(false);
        }
    }
    Ok(true)
}

fn look_at(path: &Path) -> Result<Option<fs::Metadata>, io::Error> {
    match path.symlink_metadata() {
        Ok(facts) => Ok(Some(facts)),
        Err(problem)
            if matches!(
                problem.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(None)
        }
        Err(problem) => Err(problem),
    }
}
