use std::fs;
use std::path::Path;

use proptest::prelude::*;
use proptest::sample::select;

use crate::support::folder_contents::{FolderContents, read_folder_contents};
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, PreparedTask, git, list_entries,
};

const NOTE_FILE_NAME: &str = "notes.txt";
const UNFINISHED_HEAD: &str = "ref: refs/heads/.invalid\n";
const CUT_SETTINGS: &str = "[core";

#[derive(Clone, Copy, Debug)]
pub enum HalfClone {
    WithEmptyGitFolder,
    WithoutReferences,
    WithoutHead,
    WithCutSettings,
    WithCutPacks,
}

pub fn any_half_clone() -> impl Strategy<Value = HalfClone> {
    select(vec![
        HalfClone::WithEmptyGitFolder,
        HalfClone::WithoutReferences,
        HalfClone::WithoutHead,
        HalfClone::WithCutSettings,
        HalfClone::WithCutPacks,
    ])
}

pub fn leave_half_clone(
    task: &PreparedTask,
    half_clone: HalfClone,
    note: &str,
) -> CaseResult<FolderContents> {
    let place = &task.plan.repositories[0].cached_clone;
    if place.exists() {
        fs::remove_dir_all(place)?;
    }
    let origin = &task.origins[0];
    let source = format!("file://{}", origin.display());
    let place_text = place.display().to_string();
    git(
        origin,
        &["clone", "--no-checkout", "--", &source, &place_text],
    )?;

    spoil_clone(&place.join(".git"), half_clone)?;
    fs::write(place.join(NOTE_FILE_NAME), note)?;
    Ok(read_folder_contents(place)?)
}

fn spoil_clone(git_folder: &Path, half_clone: HalfClone) -> CaseResult<()> {
    let head = git_folder.join("HEAD");
    match half_clone {
        HalfClone::WithEmptyGitFolder => {
            fs::remove_dir_all(git_folder)?;
            fs::create_dir(git_folder)?;
        }
        HalfClone::WithoutReferences => {
            fs::remove_file(git_folder.join("packed-refs"))?;
            fs::remove_dir_all(git_folder.join("refs"))?;
            fs::create_dir(git_folder.join("refs"))?;
            fs::write(head, UNFINISHED_HEAD)?;
        }
        HalfClone::WithoutHead => fs::remove_file(head)?,
        HalfClone::WithCutSettings => {
            fs::write(git_folder.join("config"), CUT_SETTINGS)?;
        }
        HalfClone::WithCutPacks => {
            cut_files_in(&git_folder.join("objects/pack"))?;
        }
    }
    Ok(())
}

fn cut_files_in(folder: &Path) -> CaseResult<()> {
    for file in list_entries(folder)? {
        let content = fs::read(&file)?;
        let cut_content = &content[..content.len() / 2];
        fs::remove_file(&file)?;
        fs::write(&file, cut_content)?;
    }
    Ok(())
}
