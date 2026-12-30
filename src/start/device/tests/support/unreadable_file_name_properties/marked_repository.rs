use std::collections::{BTreeMap, BTreeSet};

use crate::support::protection_and_paths_properties::repository_copies::{
    CaseResult, RepositoryCopy, create_repository,
};

pub const MARKER_FILE: &str = "marker.txt";

pub fn create_marked_repository(
    branch_names: &BTreeSet<String>,
) -> CaseResult<(RepositoryCopy, String)> {
    let copy = create_repository()?;
    let marker = BTreeMap::from([(MARKER_FILE.to_owned(), b"m".to_vec())]);
    let commit = copy.commit_tree(&marker)?;
    for branch_name in branch_names {
        copy.git(&["branch", "--force", branch_name, &commit])?;
    }
    Ok((copy, commit))
}
