use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use agon_modules::tasks::{
    UnfinishedWorkError, WorkingSteps, join_saved_patch, read_patch_text,
};
use proptest::collection::btree_map;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::{select, subsequence};
use tokio::runtime::Runtime;

use crate::support::runner::shared_tasks::{
    SharedTask, TaskCopy, change_file, write_files,
};
use crate::support::runner::support::{TestResult, to_case_error};
use crate::support::runner::working_steps_tests::enter_steps;

const JOINING_CASES: u32 = 12;
const USED_FOLDER_CASES: u32 = 4;
const MOST_WORKING_STEPS: usize = 2;
const HERE: usize = 0;
const ELSEWHERE: usize = 1;
const TASK_TITLE: &str = "shared-work";
const START_FILES: [(&str, &str); 2] =
    [("first.txt", "start\n"), ("second.txt", "start\n")];
const ADDED_ELSEWHERE: &str = "added.txt";
const WORKED_FILES: [&str; 3] = ["first.txt", "second.txt", "new.txt"];
const TEXTS: [&[u8]; 3] = [b"one\n", b"two\n", b"caf\xe9\n"];

type Changes = BTreeMap<&'static str, Option<&'static [u8]>>;
type FolderTexts = Vec<Option<Vec<u8>>>;

struct TwoCopies {
    _task: SharedTask,
    here: TaskCopy,
    elsewhere: TaskCopy,
}

impl TwoCopies {
    fn prepare() -> TestResult<Self> {
        let task = SharedTask::titled(TASK_TITLE, &START_FILES)?;
        Ok(Self {
            here: task.prepare_on(HERE)?,
            elsewhere: task.prepare_on(ELSEWHERE)?,
            _task: task,
        })
    }

    fn join_here(
        &self,
        steps_in_folder: &WorkingSteps,
    ) -> TestResult<Result<(), UnfinishedWorkError>> {
        join_work(&self.elsewhere, &self.here, steps_in_folder)
    }
}

fn join_work(
    source: &TaskCopy,
    target: &TaskCopy,
    steps_in_folder: &WorkingSteps,
) -> TestResult<Result<(), UnfinishedWorkError>> {
    let patch_file = source.worktree.folder.with_extension("saved");
    let patch_text = source.read_open_work()?;
    fs::write(&patch_file, read_patch_text(&patch_text)?)?;
    let worktree = &target.worktree;
    let joining = join_saved_patch(worktree, &patch_file, steps_in_folder);
    Ok(Runtime::new()?.block_on(joining))
}

fn any_changes() -> impl Strategy<Value = Changes> {
    let any_text = option::of(select(TEXTS.to_vec()));
    btree_map(select(WORKED_FILES.to_vec()), any_text, 1..=3)
}

fn change_files(folder: &Path, changes: &Changes) -> TestResult<()> {
    for (file_name, content) in changes {
        change_file(folder, file_name, *content)?;
    }
    Ok(())
}

fn read_texts(copy: &TaskCopy) -> FolderTexts {
    let mut texts = Vec::new();
    for file_name in WORKED_FILES {
        let file = copy.worktree.folder.join(file_name);
        texts.push(fs::read(file).ok());
    }
    texts
}

fn put_changes_on(
    base: &FolderTexts,
    start: &FolderTexts,
    changed: &FolderTexts,
) -> FolderTexts {
    let mut texts = base.clone();
    for (position, changed_text) in changed.iter().enumerate() {
        if *changed_text != start[position] {
            texts[position].clone_from(changed_text);
        }
    }
    texts
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(JOINING_CASES))]

    #[test]
    fn test_join_saved_patch_property_every_change_of_both_or_none(
        own_changes in any_changes(),
        saved_changes in any_changes(),
    ) {
        let copies = TwoCopies::prepare().map_err(to_case_error)?;
        let start = read_texts(&copies.here);
        change_files(&copies.here.worktree.folder, &own_changes)
            .map_err(to_case_error)?;
        change_files(&copies.elsewhere.worktree.folder, &saved_changes)
            .map_err(to_case_error)?;
        let own = read_texts(&copies.here);
        let saved = read_texts(&copies.elsewhere);
        prop_assume!(saved != start);

        let nobody = WorkingSteps::default();
        let joining = copies.join_here(&nobody).map_err(to_case_error)?;

        let joined = read_texts(&copies.here);
        let own_then_saved = put_changes_on(&own, &start, &saved);
        let saved_then_own = put_changes_on(&saved, &start, &own);
        if joining.is_ok() {
            prop_assert_eq!(&joined, &own_then_saved);
            prop_assert_eq!(&joined, &saved_then_own);
        } else {
            let is_changed_twice = (0..WORKED_FILES.len()).any(|position| {
                own[position] != start[position]
                    && saved[position] != start[position]
                    && saved[position] != own[position]
            });
            prop_assert!(is_changed_twice, "{joining:?}");
            prop_assert_eq!(&joined, &own);
        }
    }

    #[test]
    fn test_join_saved_patch_property_work_that_went_away_comes_back(
        changes in any_changes(),
        added_text in select(TEXTS.to_vec()),
    ) {
        let copies = TwoCopies::prepare().map_err(to_case_error)?;
        let start = read_texts(&copies.here);
        change_files(&copies.here.worktree.folder, &changes)
            .map_err(to_case_error)?;
        prop_assume!(read_texts(&copies.here) != start);
        let nobody = WorkingSteps::default();
        let left = join_work(&copies.here, &copies.elsewhere, &nobody)
            .map_err(to_case_error)?;
        prop_assert!(left.is_ok(), "{left:?}");
        let other_folder = &copies.elsewhere.worktree.folder;
        fs::write(other_folder.join(ADDED_ELSEWHERE), added_text)?;

        let came_back = copies.join_here(&nobody).map_err(to_case_error)?;

        prop_assert!(came_back.is_ok(), "{came_back:?}");
        let expected = read_texts(&copies.elsewhere);
        prop_assert_eq!(read_texts(&copies.here), expected);
        let added_file = copies.here.worktree.folder.join(ADDED_ELSEWHERE);
        prop_assert_eq!(fs::read(added_file)?, added_text);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(USED_FOLDER_CASES))]

    #[test]
    fn test_join_saved_patch_property_a_folder_in_use_is_never_written(
        saved_files in subsequence(WORKED_FILES.to_vec(), 1..=3),
        text in select(TEXTS.to_vec()),
        step_count in 1..=MOST_WORKING_STEPS,
    ) {
        let copies = TwoCopies::prepare().map_err(to_case_error)?;
        let start = read_texts(&copies.here);
        write_files(&copies.elsewhere.worktree.folder, &saved_files, text)
            .map_err(to_case_error)?;

        let steps_in_folder = enter_steps(step_count);
        let refused =
            copies.join_here(&steps_in_folder).map_err(to_case_error)?;
        let is_left_alone =
            matches!(refused, Err(UnfinishedWorkError::FolderInUse));
        prop_assert!(is_left_alone, "{refused:?}");
        prop_assert_eq!(read_texts(&copies.here), start);

        let nobody = WorkingSteps::default();
        let joined = copies.join_here(&nobody).map_err(to_case_error)?;
        prop_assert!(joined.is_ok(), "{joined:?}");
        let joined_again =
            copies.join_here(&steps_in_folder).map_err(to_case_error)?;
        prop_assert!(joined_again.is_ok(), "{joined_again:?}");
        let saved = read_texts(&copies.elsewhere);
        prop_assert_eq!(read_texts(&copies.here), saved);
    }
}
