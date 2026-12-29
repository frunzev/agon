use std::fs;
use std::path::{Path, PathBuf};

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::git_folder_escapes::{
    GitFolderProblem, refuse_git_folder_escapes,
};
use orchestration_hub::repository_reading::{
    RepositoryReadError, RepositoryReader,
};
use orchestration_hub::worktree_plan::WorktreeLifetime;
use orchestration_hub::worktrees::{WorktreeError, create_worktrees};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::hub_files_and_terminal_properties::held_folders::{
    any_task_id, to_case_error,
};
use crate::planted_programs::plant_link;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, branch_exists, create_new_task,
    forget_branch,
};

const LIFETIME: WorktreeLifetime = WorktreeLifetime::PerTask;
const FIRST_TASK: u128 = 1;
const SECOND_TASK: u128 = 2;
const TITLE: &str = "links";
const WRITTEN_BY_GIT: [&str; 6] = [
    "FETCH_HEAD",
    "logs/HEAD",
    "objects/info/commit-graph",
    "objects/pack/multi-pack-index",
    "packed-refs",
    "refs/heads/other",
];
const NEVER_REWRITTEN: [&str; 2] = ["hooks", "info"];
const OBJECT_FOLDERS: [&str; 3] = ["objects", "objects/info", "objects/pack"];

struct LinkedClone {
    task: PreparedTask,
    link: PathBuf,
    outside_file: PathBuf,
}

impl LinkedClone {
    fn create(git_file: &str, private_text: &str) -> CaseResult<Self> {
        let task = create_new_task(FIRST_TASK, TITLE, LIFETIME, 1)?;
        let outside_file = task.folders.temporary.path().join("outside");
        fs::write(&outside_file, private_text).map_err(to_case_error)?;
        let link = clone_of(&task).join(".git").join(git_file);
        plant_link(&link, &outside_file).map_err(to_case_error)?;
        Ok(Self {
            task,
            link,
            outside_file,
        })
    }

    fn read_outside_file(&self) -> CaseResult<String> {
        fs::read_to_string(&self.outside_file).map_err(to_case_error)
    }

    fn is_named_by(&self, problem: &WorktreeError) -> bool {
        matches!(
            problem,
            WorktreeError::GitFolder(problem)
                if is_escape_at(problem, &self.link)
        )
    }
}

fn clone_of(task: &PreparedTask) -> &Path {
    &task.plan.repositories[0].cached_clone
}

fn is_escape_at(problem: &GitFolderProblem, place: &Path) -> bool {
    matches!(problem, GitFolderProblem::Escape(path) if path == place)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_create_worktrees_property_files_outside_stay_as_they_are(
        git_file in select(WRITTEN_BY_GIT.to_vec()),
        private_text in "[a-z]{1,20}",
    ) {
        let linked = LinkedClone::create(git_file, &private_text)?;
        let sibling = linked.task.plan_sibling(SECOND_TASK, TITLE, LIFETIME)?;

        let created = create_worktrees(&sibling, &CloneLocks::default());

        let is_refused = created
            .as_ref()
            .is_err_and(|problem| linked.is_named_by(problem));
        prop_assert!(is_refused, "{created:?}");
        prop_assert_eq!(linked.read_outside_file()?, private_text);
        prop_assert!(!sibling.repositories[0].worktree.exists());
    }

    #[test]
    fn test_remove_forgotten_tasks_property_files_outside_stay_as_they_are(
        git_file in select(WRITTEN_BY_GIT.to_vec()),
        private_text in "[a-z]{1,20}",
        task_id in any_task_id(),
    ) {
        let linked = LinkedClone::create(git_file, &private_text)?;
        let task = &linked.task;

        let problems =
            forget_branch(clone_of(task), &task.plan.branch, task_id);

        let is_refused =
            problems.iter().any(|problem| linked.is_named_by(problem));
        prop_assert!(is_refused, "{problems:?}");
        prop_assert_eq!(linked.read_outside_file()?, private_text);
    }

    #[test]
    fn test_create_worktrees_property_another_object_store_is_never_used(
        object_folder in select(OBJECT_FOLDERS.to_vec()),
        title in "[a-z]{1,8}",
    ) {
        let task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let own_objects = clone_of(&task).join(".git").join(object_folder);
        let other_objects = task.folders.temporary.path().join("other");
        fs::rename(&own_objects, &other_objects).map_err(to_case_error)?;
        plant_link(&own_objects, &other_objects).map_err(to_case_error)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, LIFETIME)?;

        let created = create_worktrees(&sibling, &CloneLocks::default());

        let is_refused = created.as_ref().is_err_and(|problem| matches!(
            problem,
            WorktreeError::GitFolder(escape)
                if is_escape_at(escape, &own_objects)
        ));
        prop_assert!(is_refused, "{created:?}");
    }

    #[test]
    fn test_create_worktrees_property_another_repository_gets_no_branch(
        title in "[a-z]{1,8}",
    ) {
        let task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let other_task = create_new_task(FIRST_TASK, &title, LIFETIME, 1)?;
        let other_clone = clone_of(&other_task);
        let pointer = format!("{}\n", other_clone.join(".git").display());
        fs::write(clone_of(&task).join(".git/commondir"), pointer)
            .map_err(to_case_error)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, LIFETIME)?;

        let created = create_worktrees(&sibling, &CloneLocks::default());

        prop_assert!(!branch_exists(other_clone, &sibling.branch)?);
        prop_assert!(created.is_err());
    }

    #[test]
    fn test_open_property_a_clone_with_links_is_not_shown(
        git_file in select(WRITTEN_BY_GIT.to_vec()),
        private_text in "[a-z]{1,20}",
    ) {
        let linked = LinkedClone::create(git_file, &private_text)?;

        let opened = RepositoryReader::open(clone_of(&linked.task));

        let is_refused = matches!(
            &opened,
            Err(RepositoryReadError::GitFolder(problem))
                if is_escape_at(problem, &linked.link)
        );
        prop_assert!(is_refused, "{opened:?}");
    }

    #[test]
    fn test_refuse_git_folder_escapes_property_finds_a_link_at_any_depth(
        top_folder in "[a-g]{1,6}",
        inner_folders in vec(select(NEVER_REWRITTEN.to_vec()), 0..3),
        name in "[a-z]{1,6}",
    ) {
        let temporary = tempfile::tempdir().map_err(to_case_error)?;
        let git_folder = temporary.path().join("git");
        let mut place = git_folder.join(top_folder);
        place.extend(inner_folders);
        fs::create_dir_all(&place).map_err(to_case_error)?;
        let git_file = place.join(name);
        fs::write(&git_file, "").map_err(to_case_error)?;
        prop_assert!(refuse_git_folder_escapes(&git_folder).is_ok());

        plant_link(&git_file, temporary.path()).map_err(to_case_error)?;

        let refusal = refuse_git_folder_escapes(&git_folder);
        let is_found = refusal
            .is_err_and(|problem| is_escape_at(&problem, &git_file));
        prop_assert!(is_found);
    }

    #[test]
    fn test_refuse_git_folder_escapes_property_links_of_a_template_may_stay(
        folder in select(NEVER_REWRITTEN.to_vec()),
        name in "[a-z]{1,6}",
    ) {
        let temporary = tempfile::tempdir().map_err(to_case_error)?;
        let git_folder = temporary.path().join("git");
        let place = git_folder.join(folder);
        fs::create_dir_all(&place).map_err(to_case_error)?;
        plant_link(&place.join(name), temporary.path())
            .map_err(to_case_error)?;

        let checked = refuse_git_folder_escapes(&git_folder);

        prop_assert!(checked.is_ok());
    }
}
