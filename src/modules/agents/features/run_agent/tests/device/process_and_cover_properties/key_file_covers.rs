use std::collections::BTreeSet;

use agon_modules::agents::WorkspaceMounts;
use proptest::prelude::*;

use crate::run_agent::device::process_and_cover_properties::cover_support::{
    KEY_PATTERN, TaskTree, cover_or_fail, make_task_tree, protect,
};

pub struct CoveredKeyFiles {
    pub file_list: Vec<String>,
    pub tree: TaskTree,
    pub covered: WorkspaceMounts,
}

pub fn cover_key_files(
    files: BTreeSet<String>,
) -> Result<CoveredKeyFiles, TestCaseError> {
    let file_list: Vec<String> = files.into_iter().collect();
    let tree = make_task_tree(&file_list, &[])?;
    let protected = protect(&[KEY_PATTERN]);
    let covered = cover_or_fail(&tree.task_folder, &protected)?;
    Ok(CoveredKeyFiles {
        file_list,
        tree,
        covered,
    })
}
