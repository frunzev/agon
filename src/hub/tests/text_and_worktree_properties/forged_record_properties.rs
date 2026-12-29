use std::fs;
use std::path::PathBuf;

use orchestration_hub::leftover_removal::remove_unused_clones;
use orchestration_hub::task_mounts::find_task_mounts;
use orchestration_hub::worktree_plan::{WorktreeLifetime, WorktreePlan};
use proptest::prelude::*;

use crate::forged_records::forge_worktree_record;
use crate::git_support::RunnerFolders;
use crate::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::text_and_worktree_properties::worktree_folders::{
    CaseResult, GIT_CASES, WORK_FILE_NAME, create, create_origins,
    forget_task, git, plan_task, prepare_folders, roots_of,
};

const LIFETIME: WorktreeLifetime = WorktreeLifetime::PerTask;
const UNUSED_TASK: u128 = 1;
const WORKING_TASK: u128 = 2;

#[derive(Clone, Copy, Debug)]
enum ForgedFolder {
    OtherWorktree,
    OtherTaskFolder,
}

struct TwoClones {
    folders: RunnerFolders,
    unused: WorktreePlan,
    working: WorktreePlan,
}

impl TwoClones {
    fn create() -> CaseResult<Self> {
        let folders = prepare_folders()?;
        let origins = create_origins(&folders, 2)?;
        let (unused_origins, working_origins) = origins.split_at(1);
        let unused = plan_task(
            &folders,
            UNUSED_TASK,
            "unused",
            LIFETIME,
            unused_origins,
        )?;
        let working = plan_task(
            &folders,
            WORKING_TASK,
            "working",
            LIFETIME,
            working_origins,
        )?;
        create(&unused)?;
        create(&working)?;
        Ok(Self {
            folders,
            unused,
            working,
        })
    }

    fn name_forged_folder(&self, forged: ForgedFolder) -> PathBuf {
        match forged {
            ForgedFolder::OtherWorktree => {
                self.working.repositories[0].worktree.clone()
            }
            ForgedFolder::OtherTaskFolder => self.working.task_folder.clone(),
        }
    }

    fn remove_unused(&self) -> CaseResult<()> {
        forget_task(&self.folders, UNUSED_TASK)?;
        let roots = roots_of(&self.folders);
        let unused_address = self.unused.repositories[0].address.clone();
        let problems = remove_unused_clones(&roots, &[unused_address]);
        prop_assert!(problems.is_empty(), "{problems:?}");
        Ok(())
    }
}

fn any_forged_folder() -> impl Strategy<Value = ForgedFolder> {
    prop_oneof![
        Just(ForgedFolder::OtherWorktree),
        Just(ForgedFolder::OtherTaskFolder),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_remove_unused_clones_property_a_forged_record_removes_nothing(
        forged in any_forged_folder(),
        record_name in "[a-z]{1,8}-forged",
        unsaved in "[a-z]{1,20}",
    ) {
        let clones = TwoClones::create()?;
        let unused = &clones.unused.repositories[0];
        let forged_folder = clones.name_forged_folder(forged);
        let git_folder = unused.cached_clone.join(".git");
        forge_worktree_record(
            &git_folder,
            &record_name,
            &forged_folder,
            "main",
        )
        .map_err(to_case_error)?;
        let working_folder = &clones.working.repositories[0].worktree;
        let unsaved_file = working_folder.join(WORK_FILE_NAME);
        fs::write(&unsaved_file, &unsaved).map_err(to_case_error)?;

        clones.remove_unused()?;

        let kept = fs::read_to_string(&unsaved_file).map_err(to_case_error)?;
        prop_assert_eq!(kept, unsaved);
        prop_assert!(!unused.cached_clone.exists());
        prop_assert!(!unused.worktree.exists());
    }

    #[test]
    fn test_remove_unused_clones_property_a_repointed_worktree_is_left(
        unsaved in "[a-z]{1,20}",
    ) {
        let clones = TwoClones::create()?;
        let unused = &clones.unused.repositories[0];
        let working = &clones.working.repositories[0];
        let record = git(&unused.worktree, &["rev-parse", "--git-dir"])?;
        let record_pointer = PathBuf::from(record).join("gitdir");
        prop_assert!(record_pointer.is_file());
        let pointer = format!("{}/.git\n", working.worktree.display());
        fs::write(&record_pointer, pointer).map_err(to_case_error)?;
        let unsaved_file = working.worktree.join(WORK_FILE_NAME);
        fs::write(&unsaved_file, &unsaved).map_err(to_case_error)?;

        clones.remove_unused()?;

        prop_assert!(unsaved_file.exists());
        prop_assert!(!unused.cached_clone.exists());
    }

    #[test]
    fn test_find_task_mounts_property_a_borrowed_git_file_opens_nothing(
        replaces_the_own_file in any::<bool>(),
    ) {
        let clones = TwoClones::create()?;
        let borrower = &clones.unused;
        let own_repository = &borrower.repositories[0];
        let own_git_folder = own_repository.cached_clone.join(".git");
        let (borrowing_folder, expected) = if replaces_the_own_file {
            (own_repository.worktree.clone(), Vec::new())
        } else {
            (borrower.task_folder.join("borrowed"), vec![own_git_folder])
        };
        fs::create_dir_all(&borrowing_folder)?;
        let lender = &clones.working.repositories[0].worktree;
        fs::copy(lender.join(".git"), borrowing_folder.join(".git"))?;

        let task_folder = borrower.task_folder.canonicalize()?;
        let mounts = find_task_mounts(&task_folder, &clones.folders.cache_root)
            .map_err(to_case_error)?;

        prop_assert_eq!(mounts.git_directories, expected);
    }
}
