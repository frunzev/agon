use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use agon_modules::projects::encode_clone_folder_name;
use agon_modules::tasks::{WorktreeLifetime, WorktreePlan};
use agon_shared::git::CloneLocks;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_task::device::text_and_worktree_properties::cut_off_clones::{
    any_cut_off_moment, cut_off_clone,
};
use crate::run_task::device::text_and_worktree_properties::half_clones::{
    HalfClone, any_half_clone, leave_half_clone,
};
use crate::support::folder_contents::{FolderContents, read_folder_contents};
use crate::support::git_support::commit_file;
use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::parallel_creation::create_one;
use crate::support::text_and_worktree_properties::locked_folder::LockedFolder;
use crate::support::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, PreparedTask, WORK_FILE_NAME, create,
    create_new_task, create_origins, git, list_entries, plan_new_task,
    plan_task, prepare_folders,
};
use crate::support::worktree_support::{any_hostile_title, any_lifetime};

const FIRST_TASK: u128 = 0xbbbb_0000_0000_4000_8000_0000_0000_000b;
const SECOND_TASK: u128 = 0xcccc_0000_0000_4000_8000_0000_0000_000c;
const README_NAME: &str = "README.md";
const HALF_CLONES: &str = "half clones of";
const MISSING_COMMIT: &str = "1111111111111111111111111111111111111111\n";
const HARMLESS_FLAWS: [(&str, &str); 3] = [
    (".git/refs/heads/lost", MISSING_COMMIT),
    (".git/refs/heads/emptied", ""),
    (".git/config", ""),
];

fn place_of(task: &PreparedTask) -> &Path {
    &task.plan.repositories[0].cached_clone
}

fn has_readme(plan: &WorktreePlan) -> bool {
    plan.repositories[0].worktree.join(README_NAME).exists()
}

fn holds_only_the_clone(task: &PreparedTask) -> CaseResult<bool> {
    let entries = list_entries(&task.folders.cache_root)?;
    Ok(entries.iter().eq([place_of(task)]))
}

fn read_moved_clones(
    task: &PreparedTask,
) -> CaseResult<BTreeSet<FolderContents>> {
    let mut moved_clones = BTreeSet::new();
    for folder in list_entries(&task.folders.cache_root)? {
        if folder == place_of(task) {
            continue;
        }
        for clone in list_entries(&folder)? {
            moved_clones.insert(read_folder_contents(&clone)?);
        }
    }
    Ok(moved_clones)
}

fn plan_beside_half_clone(
    title: &str,
    lifetime: WorktreeLifetime,
    half_clone: HalfClone,
) -> CaseResult<(PreparedTask, FolderContents)> {
    let task = plan_new_task(FIRST_TASK, title, lifetime, 1)?;
    let left_clone = leave_half_clone(&task, half_clone, title)?;
    Ok((task, left_clone))
}

fn name_half_clones_folder(task: &PreparedTask) -> String {
    let address = &task.plan.repositories[0].address;
    encode_clone_folder_name(&format!("{HALF_CLONES} {address}"))
}

fn read_refusal(plan: &WorktreePlan) -> CaseResult<String> {
    create_one(plan, &CloneLocks::default())
        .err()
        .ok_or_else(|| to_case_error("the worktrees were created"))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_make_whole_clone_property_a_cut_off_clone_is_made_anew(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        moment in any_cut_off_moment(),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        cut_off_clone(&task.folders, &task.plan, &task.origins[0], moment)?;

        create(&task.plan)?;

        prop_assert!(has_readme(&task.plan));
        prop_assert!(holds_only_the_clone(&task)?);
    }

    #[test]
    fn test_name_folder_beside_property_what_others_left_stays(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        moment in any_cut_off_moment(),
        own_folder_name in "(unfinished|half)?[ _a-z0-9]{1,20}",
    ) {
        let folders = prepare_folders()?;
        let origins = create_origins(&folders, 2)?;
        let (cut_off, other) = origins.split_at(1);
        let cut_off_plan =
            plan_task(&folders, FIRST_TASK, &title, lifetime, cut_off)?;
        let other_plan =
            plan_task(&folders, SECOND_TASK, &title, lifetime, other)?;
        cut_off_clone(&folders, &cut_off_plan, &origins[0], moment)?;
        let own_folder = folders.cache_root.join(own_folder_name);
        fs::create_dir(&own_folder)?;
        fs::write(own_folder.join(WORK_FILE_NAME), &title)?;
        let contents_before = read_folder_contents(&folders.cache_root)?;

        create(&other_plan)?;

        let contents_after = read_folder_contents(&folders.cache_root)?;
        for (name, content) in contents_before {
            let is_kept = contents_after.get(&name) == Some(&content);
            prop_assert!(is_kept, "{name}");
        }
    }

    #[test]
    fn test_put_half_clone_aside_property_every_file_is_kept(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        half_clones in proptest::collection::vec(any_half_clone(), 1..3),
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let mut left_clones = BTreeSet::new();

        for (task_number, half_clone) in (FIRST_TASK..).zip(half_clones) {
            let note = task_number.to_string();
            left_clones.insert(leave_half_clone(&task, half_clone, &note)?);
            let plan = task.plan_sibling(task_number, &title, lifetime)?;
            create(&plan)?;
            prop_assert!(has_readme(&plan));
        }

        let is_every_file_kept = read_moved_clones(&task)? == left_clones;
        prop_assert!(is_every_file_kept);
    }

    #[test]
    fn test_make_whole_clone_property_without_a_server_nothing_moves(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        half_clone in any_half_clone(),
    ) {
        let (task, left_clone) =
            plan_beside_half_clone(&title, lifetime, half_clone)?;
        fs::remove_dir_all(&task.origins[0])?;

        read_refusal(&task.plan)?;

        let files_at_its_place = read_folder_contents(place_of(&task))?;
        prop_assert!(files_at_its_place == left_clone);
        prop_assert!(read_moved_clones(&task)?.is_empty());
    }

    #[test]
    fn test_change_folder_error_property_a_taken_folder_moves_nothing(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        half_clone in any_half_clone(),
    ) {
        let (task, left_clone) =
            plan_beside_half_clone(&title, lifetime, half_clone)?;
        let folder_name = name_half_clones_folder(&task);
        fs::write(task.folders.cache_root.join(&folder_name), &title)?;

        let refusal = read_refusal(&task.plan)?;

        prop_assert!(refusal.contains(&folder_name), "{refusal}");
        let files_at_its_place = read_folder_contents(place_of(&task))?;
        prop_assert!(files_at_its_place == left_clone);
    }

    #[test]
    fn test_move_folder_property_a_locked_folder_moves_nothing(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        half_clone in any_half_clone(),
    ) {
        let (task, left_clone) =
            plan_beside_half_clone(&title, lifetime, half_clone)?;
        let folder_name = name_half_clones_folder(&task);
        let half_clones = task.folders.cache_root.join(&folder_name);
        let locked_folder = LockedFolder::create(&half_clones)?;

        let refusal = read_refusal(&task.plan)?;

        prop_assert!(refusal.contains(&folder_name), "{refusal}");
        prop_assert!(locked_folder.still_holds_its_file());
        let files_at_its_place = read_folder_contents(place_of(&task))?;
        prop_assert!(files_at_its_place == left_clone);
    }

    #[test]
    fn test_make_whole_clone_property_an_empty_repository_is_named(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        attempt_count in 1_usize..3,
    ) {
        let task = plan_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let origin = &task.origins[0];
        fs::remove_dir_all(origin.join(".git"))?;
        git(origin, &["init", "--quiet", "--initial-branch=main"])?;

        for _ in 0..attempt_count {
            let refusal = read_refusal(&task.plan)?;
            let address = &task.plan.repositories[0].address;
            prop_assert!(refusal.contains(address), "{refusal}");
            prop_assert!(!place_of(&task).exists());
        }
        commit_file(origin, README_NAME, "hello").map_err(to_case_error)?;
        create(&task.plan)?;

        prop_assert!(has_readme(&task.plan));
        prop_assert!(holds_only_the_clone(&task)?);
    }

    #[test]
    fn test_has_readable_commit_property_a_flawed_clone_keeps_its_place(
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        (flawed_file, flaw) in select(HARMLESS_FLAWS.to_vec()),
    ) {
        let task = create_new_task(FIRST_TASK, &title, lifetime, 1)?;
        let worktree = task.first_worktree();
        commit_file(worktree, WORK_FILE_NAME, "work").map_err(to_case_error)?;
        let commit = git(worktree, &["rev-parse", "HEAD"])?;
        fs::write(place_of(&task).join(flawed_file), flaw)?;
        let sibling = task.plan_sibling(SECOND_TASK, &title, lifetime)?;

        let _any_outcome = create_one(&sibling, &CloneLocks::default());

        git(place_of(&task), &["cat-file", "-e", &commit])?;
        prop_assert!(read_moved_clones(&task)?.is_empty());
    }
}
