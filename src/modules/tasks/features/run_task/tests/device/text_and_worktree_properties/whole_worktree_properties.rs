use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use agon_modules::tasks::{WorktreeOrigin, is_folder_of_run};
use agon_shared::git::CloneLocks;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_task::device::text_and_worktree_properties::cut_off_worktrees::{
    CUT_OFF_TASK, RunningGit, TRACKED_FILE_NAMES, TwoTasks,
};
use crate::run_task::device::worktree_requests::any_worktree_request;
use crate::support::folder_contents::read_folder_contents;
use crate::support::parallel_creation::create_one;
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, WORK_FILE_NAME, create, forget_task, git, list_entries,
};
use crate::support::worktree_support::{
    any_hostile_title, any_lifetime, plan_or_fail,
};

const CUT_OFF_CASES: u32 = 3;
const WORKTREE_LINE_PREFIX: &str = "worktree ";
const UNREADABLE_FOLDER: &str = "could not read the folder";

impl TwoTasks {
    fn cut_off_place(&self) -> &Path {
        &self.cut_off.repositories[0].worktree
    }

    fn list_folders_git_knows(&self) -> CaseResult<BTreeSet<PathBuf>> {
        let clone = &self.cut_off.repositories[0].cached_clone;
        let listing = git(clone, &["worktree", "list", "--porcelain"])?;
        let mut folders = BTreeSet::new();
        for line in listing.lines() {
            if let Some(folder) = line.strip_prefix(WORKTREE_LINE_PREFIX) {
                folders.insert(PathBuf::from(folder));
            }
        }
        Ok(folders)
    }

    fn check_both_are_whole(&self) -> CaseResult<()> {
        let place = self.cut_off_place();
        for name in TRACKED_FILE_NAMES {
            prop_assert!(place.join(name).exists(), "{name} is missing");
        }
        let finished_place = self.finished.first_worktree();
        for worktree in [place, finished_place] {
            let open_changes = git(worktree, &["status", "--porcelain"])?;
            prop_assert_eq!(open_changes, "");
        }

        let clone = &self.cut_off.repositories[0].cached_clone;
        let expected_folders = BTreeSet::from([
            clone.canonicalize()?,
            finished_place.canonicalize()?,
            place.canonicalize()?,
        ]);
        prop_assert_eq!(self.list_folders_git_knows()?, expected_folders);
        let worktrees_root = &self.finished.folders.worktrees_root;
        let expected_entries = BTreeSet::from([
            self.finished.plan.task_folder.clone(),
            self.cut_off.task_folder.clone(),
        ]);
        prop_assert_eq!(list_entries(worktrees_root)?, expected_entries);
        Ok(())
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CUT_OFF_CASES))]

    #[test]
    fn test_add_task_worktree_property_a_cut_off_folder_is_filled_anew(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        waiting_file in select(TRACKED_FILE_NAMES.to_vec()),
    ) {
        let tasks = TwoTasks::plan_and_cut_off_filling(
            &title,
            lifetime,
            waiting_file,
        )?;

        let prepared = create(&tasks.cut_off)?;

        prop_assert_eq!(prepared.worktrees[0].origin, WorktreeOrigin::Created);
        tasks.check_both_are_whole()?;
    }

    #[test]
    fn test_remove_cut_off_worktrees_property_an_older_git_harms_nobody(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        waiting_file in select(TRACKED_FILE_NAMES.to_vec()),
    ) {
        let tasks = TwoTasks::plan(&title, lifetime, waiting_file)?;
        let older_git = RunningGit::begin_to_fill(&tasks)?;

        create(&tasks.cut_off)?;
        older_git.end()?;

        tasks.check_both_are_whole()?;
    }

    #[test]
    fn test_remove_cut_off_worktrees_property_a_file_in_the_way_is_kept(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        waiting_file in select(TRACKED_FILE_NAMES.to_vec()),
    ) {
        let tasks = TwoTasks::plan(&title, lifetime, waiting_file)?;
        let in_the_way = &tasks.cut_off.repositories[0].unfinished_worktrees;
        fs::write(in_the_way, &title)?;

        let outcome = create_one(&tasks.cut_off, &CloneLocks::default());

        let refusal = outcome.err().unwrap_or_default();
        prop_assert!(refusal.contains(UNREADABLE_FOLDER), "{refusal}");
        prop_assert_eq!(fs::read_to_string(in_the_way)?, title);
    }

    #[test]
    fn test_read_task_id_of_held_folder_property_a_forgotten_task_goes(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        waiting_file in select(TRACKED_FILE_NAMES.to_vec()),
    ) {
        let tasks = TwoTasks::plan_and_cut_off_filling(
            &title,
            lifetime,
            waiting_file,
        )?;

        forget_task(&tasks.finished.folders, CUT_OFF_TASK)?;

        let worktrees_root = &tasks.finished.folders.worktrees_root;
        let finished_folder = tasks.finished.plan.task_folder.clone();
        prop_assert_eq!(
            list_entries(worktrees_root)?,
            BTreeSet::from([finished_folder])
        );
    }

    #[test]
    fn test_add_task_worktree_property_a_folder_at_its_place_stays_as_it_is(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        waiting_file in select(TRACKED_FILE_NAMES.to_vec()),
    ) {
        let tasks = TwoTasks::plan(&title, lifetime, waiting_file)?;
        let clone = &tasks.cut_off.repositories[0].cached_clone;
        let place = tasks.cut_off_place();
        let place_text = place.display().to_string();
        git(
            clone,
            &[
                "worktree",
                "add",
                "--no-checkout",
                "--lock",
                "-b",
                &tasks.cut_off.branch,
                &place_text,
            ],
        )?;
        fs::write(place.join(WORK_FILE_NAME), &title)?;
        let left_files = read_folder_contents(place)?;

        let prepared = create(&tasks.cut_off)?;

        prop_assert_eq!(prepared.worktrees[0].origin, WorktreeOrigin::Reused);
        let is_untouched = read_folder_contents(place)? == left_files;
        prop_assert!(is_untouched);
    }

    #[test]
    fn test_remove_empty_folder_property_what_lies_at_the_place_stays(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        waiting_file in select(TRACKED_FILE_NAMES.to_vec()),
    ) {
        let tasks = TwoTasks::plan(&title, lifetime, waiting_file)?;
        let place = tasks.cut_off_place();
        fs::create_dir_all(place)?;
        let note = place.join(WORK_FILE_NAME);
        fs::write(&note, &title)?;

        let outcome = create_one(&tasks.cut_off, &CloneLocks::default());

        prop_assert!(outcome.is_err());
        prop_assert_eq!(fs::read_to_string(&note)?, title);
        prop_assert_eq!(list_entries(place)?, BTreeSet::from([note]));
    }
}

proptest! {
    #[test]
    fn test_name_unfinished_folder_property_it_is_never_the_folder_of_a_run(
        request in any_worktree_request(),
        run_number in any::<u32>(),
    ) {
        let plan = plan_or_fail(&request)?;
        let unfinished_worktrees = &plan.repositories[0].unfinished_worktrees;

        let folder_name = unfinished_worktrees.file_name().unwrap_or_default();
        let folder_name = folder_name.to_string_lossy();
        let is_of_run =
            is_folder_of_run(&folder_name, request.task_id, run_number);
        prop_assert!(!is_of_run, "{folder_name}");
        prop_assert_eq!(
            unfinished_worktrees.parent(),
            plan.task_folder.parent()
        );
    }
}
