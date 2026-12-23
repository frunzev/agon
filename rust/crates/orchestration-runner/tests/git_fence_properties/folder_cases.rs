use std::collections::BTreeMap;

use proptest::prelude::*;

pub type FolderFiles = BTreeMap<String, String>;

const FOLDER_NAME_PATTERN: &str = "[a-z\u{e9}][a-z0-9 \u{e9}-]{0,8}";
const FILE_NAME_PATTERN: &str = "[a-z]{1,6}\\.md";
const FILE_TEXT_PATTERN: &str = "[a-z \u{e9}\u{4e2d}]{0,16}";
const MOST_FILES: usize = 3;

#[derive(Clone, Copy, Debug)]
pub enum FolderShape {
    WithoutRepository,
    ReachedThroughParentStep,
    EmptyGitFolder,
    BrokenGitLink,
    OwnRepository,
}

#[derive(Debug)]
pub struct FolderCase {
    pub name: String,
    pub files: FolderFiles,
    pub shape: FolderShape,
}

pub fn folder_case_strategy(
    shapes: impl Strategy<Value = FolderShape>,
) -> impl Strategy<Value = FolderCase> {
    let files = prop::collection::btree_map(
        FILE_NAME_PATTERN,
        FILE_TEXT_PATTERN,
        0..=MOST_FILES,
    );
    (FOLDER_NAME_PATTERN, files, shapes)
        .prop_map(|(name, files, shape)| FolderCase { name, files, shape })
}

pub fn shape_without_git_strategy() -> impl Strategy<Value = FolderShape> {
    prop_oneof![
        Just(FolderShape::WithoutRepository),
        Just(FolderShape::ReachedThroughParentStep),
    ]
}

pub fn refused_shape_strategy() -> impl Strategy<Value = FolderShape> {
    prop_oneof![
        Just(FolderShape::WithoutRepository),
        Just(FolderShape::ReachedThroughParentStep),
        Just(FolderShape::EmptyGitFolder),
        Just(FolderShape::BrokenGitLink),
    ]
}
