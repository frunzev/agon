use std::path::PathBuf;

use agon_modules::agents::guard_with_seatbelt;
use agon_shared::processes::GuardProblem;
use proptest::prelude::*;

use crate::run_agent::device::local_process_guard_properties::guarded_folders::{
    GuardedFolders, command_of, prepare_folders, to_case_error,
};

const GUARD_CASES: u32 = 6;
const MISSING_FOLDER: &str = "missing-folder";

type FolderChoice = fn(&mut GuardedFolders) -> &mut PathBuf;

fn any_needed_folder() -> impl Strategy<Value = FolderChoice> {
    prop_oneof![
        Just((|folders| &mut folders.guard.home) as FolderChoice),
        Just(
            (|folders| &mut folders.guard.private_folders[0]) as FolderChoice
        ),
        Just((|folders| &mut folders.mounts.task_folder) as FolderChoice),
        Just(
            (|folders| &mut folders.mounts.git_directories[0]) as FolderChoice
        ),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GUARD_CASES))]

    #[test]
    fn test_guard_local_process_property_private_files_stay_hidden(
        home_name in "[a-z \"()]{0,8}[a-z]",
        inside in "[a-z]{1,8}(/[a-z]{1,8}){0,2}",
    ) {
        let folders =
            prepare_folders(&home_name, 1).map_err(to_case_error)?;
        let program = folders.program.display().to_string();

        let guarded = folders.guard_program(&program)?;

        let hidden_folders =
            [&folders.guard.home, &folders.guard.private_folders[0]];
        for hidden_folder in hidden_folders {
            let hidden_file = hidden_folder.join(&inside);
            prop_assert!(!guarded.can_read(&hidden_file));
            prop_assert!(!guarded.can_change(&hidden_file));
        }
        for rule in &guarded.rules {
            prop_assert!(!rule.contains("homes"), "{}", rule);
        }
    }

    #[test]
    fn test_guard_local_process_property_only_the_task_can_change(
        git_directory_count in 0_usize..4,
        inside in "[a-z]{1,8}(/[a-z]{1,8}){0,2}",
        outside in "/opt/[a-z]{1,8}/[a-z]{1,8}",
    ) {
        let folders = prepare_folders("home", git_directory_count)
            .map_err(to_case_error)?;
        let program = folders.program.display().to_string();

        let guarded = folders.guard_program(&program)?;

        let task_file = folders.mounts.task_folder.join(&inside);
        prop_assert!(guarded.can_read(&task_file));
        prop_assert!(guarded.can_change(&task_file));
        prop_assert!(guarded.can_read(&PathBuf::from(&outside)));
        prop_assert!(!guarded.can_change(&PathBuf::from(&outside)));
        for git_directory in &folders.mounts.git_directories {
            let objects = git_directory.join("objects").join(&inside);
            prop_assert!(guarded.can_change(&objects));
            for unchangeable in ["hooks", "config"] {
                let settings = git_directory.join(unchangeable);
                prop_assert!(guarded.can_read(&settings));
                prop_assert!(!guarded.can_change(&settings));
                prop_assert!(!guarded.can_change(&settings.join(&inside)));
            }
        }
    }

    #[test]
    fn test_guard_local_process_property_missing_folders_are_named(
        choose_folder in any_needed_folder(),
        name in "[a-z]{1,8}",
    ) {
        let mut folders =
            prepare_folders("home", 1).map_err(to_case_error)?;
        let missing_folder = folders.root.join(MISSING_FOLDER).join(name);
        choose_folder(&mut folders).clone_from(&missing_folder);
        let command = command_of(&folders.program.display().to_string(), &[]);

        let guarded =
            guard_with_seatbelt(&command, &folders.mounts, &folders.guard);

        let Err(GuardProblem::FolderUnusable { folder, .. }) = guarded else {
            return Err(TestCaseError::fail("the folder must be missing"));
        };
        prop_assert_eq!(folder, missing_folder.display().to_string());
    }
}
