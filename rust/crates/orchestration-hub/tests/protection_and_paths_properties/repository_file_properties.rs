use std::fs;

use orchestration_core::repository_files::{FilePreview, RepositoryEntryKind};
use orchestration_hub::repository_reading::{
    RepositoryReadError, RepositoryReader,
};
use proptest::prelude::*;

use crate::protection_and_paths_properties::hook_running::to_case_error;
use crate::protection_and_paths_properties::repository_copies::{
    CaseResult, FileTree, MAIN_BRANCH, REPOSITORY_CASES, RepositoryCopy,
    any_file_tree, create_empty_folder, create_repository, list_main_folder,
    read_main_file,
};

fn open_committed_reader(
    files: &FileTree,
) -> CaseResult<(RepositoryCopy, RepositoryReader)> {
    let copy = create_repository()?;
    copy.commit_tree(files)?;
    let reader = copy.open_reader()?;
    Ok((copy, reader))
}

fn any_tree_and_file() -> impl Strategy<Value = (FileTree, String)> {
    any_file_tree().prop_flat_map(|files| {
        let paths: Vec<String> = files.keys().cloned().collect();
        (Just(files), proptest::sample::select(paths))
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPOSITORY_CASES))]

    #[test]
    fn test_repository_reader_open_property_needs_a_git_folder(
        folders in proptest::collection::vec("[a-z]{1,6}", 0..3),
        is_git_file in any::<bool>(),
    ) {
        let temporary = create_empty_folder()?;
        let mut place = temporary.path().to_path_buf();
        for folder in &folders {
            place.push(folder);
        }
        fs::create_dir_all(&place).map_err(to_case_error)?;
        if is_git_file {
            fs::write(place.join(".git"), "gitdir: elsewhere")
                .map_err(to_case_error)?;
        }

        let opened = RepositoryReader::open(&place);

        prop_assert!(matches!(opened, Err(RepositoryReadError::NoCopy)));
    }

    #[test]
    fn test_list_folder_property_folders_first_then_names_ignoring_case(
        files in any_file_tree(),
    ) {
        let (_copy, reader) = open_committed_reader(&files)?;

        let entries = list_main_folder(&reader, "")?;

        for pair in entries.windows(2) {
            let first_is_file = pair[0].kind != RepositoryEntryKind::Folder;
            let second_is_file = pair[1].kind != RepositoryEntryKind::Folder;
            let first_key = (first_is_file, pair[0].name.to_lowercase());
            let second_key = (second_is_file, pair[1].name.to_lowercase());
            prop_assert!(first_key <= second_key, "{:?}", entries);
        }
    }

    #[test]
    fn test_read_tree_property_a_file_is_not_a_folder(
        (files, file_path) in any_tree_and_file(),
    ) {
        let (_copy, reader) = open_committed_reader(&files)?;

        let listing = reader.list_folder(MAIN_BRANCH, &file_path);
        let inside = reader.read_file(MAIN_BRANCH, &format!("{file_path}/x"));

        let is_not_folder =
            matches!(listing, Err(RepositoryReadError::NotAFolder(_)));
        prop_assert!(is_not_folder, "{:?}", listing);
        let is_not_found =
            matches!(inside, Err(RepositoryReadError::NotFound(_)));
        prop_assert!(is_not_found, "{:?}", inside);
    }

    #[test]
    fn test_read_file_property_text_comes_back_whole(
        (files, file_path) in any_tree_and_file(),
    ) {
        let (_copy, reader) = open_committed_reader(&files)?;
        let content = &files[&file_path];

        let file = read_main_file(&reader, &file_path)?;

        prop_assert_eq!(&file.path, &file_path);
        prop_assert_eq!(file.size, content.len() as u64);
        let text = String::from_utf8_lossy(content).into_owned();
        prop_assert_eq!(file.preview, FilePreview::Text { text });
    }
}
