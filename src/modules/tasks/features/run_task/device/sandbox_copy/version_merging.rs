use std::fs;
use std::path::Path;

use super::SandboxCopyError;
use super::plain_git::PlainGit;
use super::repository_copy::name_beside;
use super::rules::{ChangedEntry, TreeEntry};
use super::sandbox_knowledge::SandboxKnowledge;

const MERGE_NAMES: [&str; 3] = ["computer", "before", "sandbox"];
const LARGEST_MERGED_FILE: u64 = 16 * 1024 * 1024;

pub(super) async fn join_versions(
    git: &PlainGit<'_>,
    index: &Path,
    knowledge: &SandboxKnowledge,
    entry: &ChangedEntry,
    own_change: Option<ChangedEntry>,
) -> Result<TreeEntry, SandboxCopyError> {
    let mut wanted = TreeEntry {
        path: entry.path.clone(),
        mode: entry.new_mode.clone(),
        object: entry.new_object.clone(),
    };
    if let Some(own_change) = own_change
        && own_change.is_plain_change()
        && entry.is_plain_change()
        && knowledge.has_object(&entry.old_object)
    {
        let versions = [
            own_change.new_object.as_str(),
            entry.old_object.as_str(),
            entry.new_object.as_str(),
        ];
        let merged = merge_versions(git, index, versions).await?;
        wanted.object = merged.unwrap_or(wanted.object);
    }
    Ok(wanted)
}

async fn merge_versions(
    git: &PlainGit<'_>,
    index: &Path,
    versions: [&str; 3],
) -> Result<Option<String>, SandboxCopyError> {
    for version in versions {
        let size = git.read(&["cat-file", "-s", version]).await?;
        let is_small = size
            .parse()
            .is_ok_and(|size: u64| size <= LARGEST_MERGED_FILE);
        if !is_small {
            return Ok(None);
        }
    }
    let folder = name_beside(index, "merge");
    fs::create_dir_all(&folder)?;
    let merging = merge_in_folder(git, &folder, versions).await;
    fs::remove_dir_all(&folder)?;
    merging
}

async fn merge_in_folder(
    git: &PlainGit<'_>,
    folder: &Path,
    versions: [&str; 3],
) -> Result<Option<String>, SandboxCopyError> {
    let mut files = Vec::new();
    for (name, version) in MERGE_NAMES.iter().zip(versions) {
        let contents = git.run(&["cat-file", "blob", version], &[]).await?;
        let file = folder.join(name);
        fs::write(&file, contents)?;
        files.push(file.display().to_string());
    }
    let mut merging = vec!["merge-file", "-p", "--quiet", "--theirs"];
    merging.extend(files.iter().map(String::as_str));
    let Ok(merged) = git.run(&merging, &[]).await else {
        return Ok(None);
    };
    let storing = ["hash-object", "-w", "--stdin"];
    let stored = git.run(&storing, &merged).await?;
    let object = String::from_utf8_lossy(&stored).trim().to_owned();
    Ok(Some(object))
}
