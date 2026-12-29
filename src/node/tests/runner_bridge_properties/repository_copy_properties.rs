use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use orchestration_core::identifiers::ProjectId;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_core::repository_files::{FilePreview, RepositoryEntry};
use orchestration_hub::cached_clones::cached_clone_folder;
use orchestration_node::live_link_messages::{
    FileAnswer, FileRequest, RepositoryReference,
};
use orchestration_node::node_error::NodeError;
use orchestration_node::runner_bridge::{HiddenFiles, RepositoryCopies};
use proptest::prelude::*;
use tempfile::TempDir;
use uuid::Uuid;

use crate::support::git_origin::run_git;
use crate::support::test_device::fail;

const COPY_CASES: u32 = 2;
const ADDRESS: &str = "local:office:/projects/app";
const CLONED_ADDRESS: &str = "github.com/acme/app";
const MAIN_BRANCH: &str = "main";
const INNER_FOLDER: &str = "inner";
const OUTSIDE_TEXT: &str = "outside text";
const NAME_PATTERN: &str = "[a-z]{2,8}";

struct FolderCase {
    places: TempDir,
    folder: PathBuf,
}

impl FolderCase {
    fn cache_root(&self) -> PathBuf {
        self.places.path().join("cache")
    }

    fn clone_as(&self, address: &str) -> Result<PathBuf, TestCaseError> {
        let clone = cached_clone_folder(&self.cache_root(), address);
        let folder_text = self.folder.display().to_string();
        let clone_text = clone.display().to_string();
        run_git(
            self.places.path(),
            &["clone", "--quiet", &folder_text, &clone_text],
        )
        .map_err(fail)?;
        Ok(clone)
    }

    fn copies(
        &self,
        folder: &Path,
        patterns: Vec<String>,
    ) -> Result<RepositoryCopies, TestCaseError> {
        RepositoryCopies::with_own_folder(
            &self.cache_root(),
            ADDRESS,
            folder.to_path_buf(),
            ProtectedFiles { patterns },
        )
        .map_err(fail)
    }
}

fn commit_all(folder: &Path) -> Result<(), TestCaseError> {
    run_git(folder, &["add", "--all"]).map_err(fail)?;
    run_git(folder, &["commit", "--quiet", "--message", "Change"])
        .map_err(fail)?;
    Ok(())
}

fn commit_file(
    folder: &Path,
    path: &str,
    text: &str,
) -> Result<(), TestCaseError> {
    let file = folder.join(path);
    let parent = file.parent().ok_or_else(|| fail("no parent"))?;
    fs::create_dir_all(parent).map_err(fail)?;
    fs::write(file, text).map_err(fail)?;
    commit_all(folder)
}

fn start_folder(names: &[String]) -> Result<FolderCase, TestCaseError> {
    let places = TempDir::new().map_err(fail)?;
    let folder = places.path().join("app");
    fs::create_dir(&folder).map_err(fail)?;
    run_git(&folder, &["init", "--quiet", "--initial-branch=main"])
        .map_err(fail)?;
    for name in names {
        commit_file(&folder, name, name)?;
        commit_file(&folder, &format!("{INNER_FOLDER}/{name}"), name)?;
    }
    Ok(FolderCase { places, folder })
}

fn reference() -> RepositoryReference {
    RepositoryReference {
        project_id: ProjectId(Uuid::nil()),
        address: ADDRESS.to_owned(),
    }
}

fn list_names(
    copies: &RepositoryCopies,
    branch: &str,
    folder: &str,
) -> Result<Vec<String>, NodeError> {
    let answer = copies.answer(FileRequest::ListFolder {
        repository: reference(),
        branch: branch.to_owned(),
        folder: folder.to_owned(),
    })?;
    let mut names = Vec::new();
    if let FileAnswer::Folder { entries } = answer {
        for RepositoryEntry { name, .. } in entries {
            names.push(name);
        }
    }
    Ok(names)
}

fn read_on_main(
    copies: &RepositoryCopies,
    path: &str,
) -> Result<FilePreview, NodeError> {
    let answer = copies.answer(FileRequest::ReadFile {
        repository: reference(),
        branch: MAIN_BRANCH.to_owned(),
        path: path.to_owned(),
    })?;
    match answer {
        FileAnswer::File { file } => Ok(file.preview),
        other => panic!("the copies answered {other:?}"),
    }
}

fn two_names() -> impl Strategy<Value = (String, String)> {
    (NAME_PATTERN, NAME_PATTERN).prop_filter("distinct", |(first, second)| {
        let names = [first.as_str(), second.as_str()];
        first != second && !names.contains(&INNER_FOLDER)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COPY_CASES))]

    #[test]
    fn test_answer_property_hidden_files_are_neither_listed_nor_read(
        (hidden, shown) in two_names(),
        names_the_folder in any::<bool>(),
        opens_through_a_link in any::<bool>(),
    ) {
        let case = start_folder(&[hidden.clone(), shown.clone()])?;
        let pattern = if names_the_folder {
            format!("{}/{hidden}", case.folder.display())
        } else {
            hidden.clone()
        };
        let link = case.places.path().join("link");
        symlink(&case.folder, &link).map_err(fail)?;
        let real_folder = case.folder.canonicalize().map_err(fail)?;
        let pattern = if opens_through_a_link && names_the_folder {
            format!("{}/{hidden}", real_folder.display())
        } else {
            pattern
        };
        let opened = if opens_through_a_link { &link } else { &case.folder };
        let copies = case.copies(opened, vec![pattern])?;

        let listed = list_names(&copies, MAIN_BRANCH, "").map_err(fail)?;
        let read = read_on_main(&copies, &hidden);

        prop_assert!(!listed.contains(&hidden), "{:?}", listed);
        prop_assert!(listed.contains(&shown), "{:?}", listed);
        prop_assert!(matches!(read, Err(NodeError::HiddenFile(_))));
        prop_assert!(read_on_main(&copies, &shown).is_ok());
    }

    #[test]
    fn test_answer_property_a_hidden_folder_is_closed(
        (name, _other) in two_names(),
    ) {
        let case = start_folder(std::slice::from_ref(&name))?;
        let patterns = vec![format!("{INNER_FOLDER}/**")];
        let copies = case.copies(&case.folder, patterns)?;

        let listing = list_names(&copies, MAIN_BRANCH, INNER_FOLDER);
        let read = read_on_main(&copies, &format!("{INNER_FOLDER}/{name}"));

        prop_assert!(matches!(listing, Err(NodeError::HiddenFile(_))));
        prop_assert!(matches!(read, Err(NodeError::HiddenFile(_))));
    }

    #[test]
    fn test_answer_property_links_never_show_what_is_outside(
        (name, link_name) in two_names(),
    ) {
        let case = start_folder(std::slice::from_ref(&name))?;
        let outside = case.places.path().join("outside");
        fs::create_dir(&outside).map_err(fail)?;
        fs::write(outside.join(&name), OUTSIDE_TEXT).map_err(fail)?;
        symlink(&outside, case.folder.join(&link_name)).map_err(fail)?;
        commit_all(&case.folder)?;
        let copies = case.copies(&case.folder, Vec::new())?;

        let link = read_on_main(&copies, &link_name).map_err(fail)?;
        let through_link =
            read_on_main(&copies, &format!("{link_name}/{name}"));
        let above = read_on_main(&copies, &format!("../outside/{name}"));

        prop_assert_eq!(link, FilePreview::Link);
        prop_assert!(through_link.is_err());
        prop_assert!(above.is_err());
    }

    #[test]
    fn test_answer_property_a_new_commit_shows_beside_an_older_clone(
        (old_name, new_name) in two_names(),
    ) {
        let case = start_folder(std::slice::from_ref(&old_name))?;
        let clone = case.clone_as(ADDRESS)?;
        let task_branch = format!("task/{old_name}");
        run_git(&clone, &["branch", &task_branch]).map_err(fail)?;
        commit_file(&case.folder, &new_name, "new")?;
        let copies = case.copies(&case.folder, Vec::new())?;

        let on_main = list_names(&copies, MAIN_BRANCH, "").map_err(fail)?;
        let on_task = list_names(&copies, &task_branch, "").map_err(fail)?;
        let branches = copies
            .answer(FileRequest::ListBranches { repository: reference() })
            .map_err(fail)?;

        prop_assert!(on_main.contains(&new_name), "{:?}", on_main);
        prop_assert!(!on_task.contains(&new_name), "{:?}", on_task);
        let FileAnswer::Branches { branches } = branches else {
            return Err(fail("no branches"));
        };
        prop_assert_eq!(branches.task_branches, vec![task_branch]);
        prop_assert_eq!(branches.branches, vec![MAIN_BRANCH.to_owned()]);
    }

    #[test]
    fn test_answer_property_a_clone_hides_by_repository_not_by_storage(
        (hidden, shown) in two_names(),
    ) {
        let case = start_folder(&[hidden.clone(), shown.clone()])?;
        case.clone_as(CLONED_ADDRESS)?;
        let patterns = [format!("app/{hidden}"), "github*".to_owned()];
        let copies = RepositoryCopies::cached_only(
            &case.cache_root(),
            CLONED_ADDRESS,
            ProtectedFiles { patterns: patterns.to_vec() },
        );

        let listed = list_names(&copies, MAIN_BRANCH, "").map_err(fail)?;
        let read = read_on_main(&copies, &hidden);
        let inner_path = format!("{INNER_FOLDER}/{hidden}");

        prop_assert_eq!(listed, vec![INNER_FOLDER.to_owned(), shown]);
        prop_assert!(matches!(read, Err(NodeError::HiddenFile(_))));
        prop_assert!(read_on_main(&copies, &inner_path).is_ok());
    }

    #[test]
    fn test_hides_property_a_home_pattern_covers_a_folder_in_the_home(
        name in NAME_PATTERN,
    ) {
        let home = std::env::home_dir().ok_or_else(|| fail("no home"))?;
        let patterns = vec![format!("~/{name}")];
        let hidden_files =
            HiddenFiles::of_folder(&home, ProtectedFiles { patterns })
                .map_err(fail)?;

        let deeper = format!("{name}/deeper");
        let neighbour = format!("other-{name}");
        prop_assert!(hidden_files.hides(&name));
        prop_assert!(hidden_files.hides(&deeper));
        prop_assert!(!hidden_files.hides(&neighbour));
    }
}
