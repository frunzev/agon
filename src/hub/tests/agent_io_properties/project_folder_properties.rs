use std::path::PathBuf;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::project_folder_options::{
    PROJECT_FOLDER_OPTION, add_project_folders,
};
use proptest::collection::{btree_map, vec};
use proptest::option;
use proptest::prelude::*;

fn any_command() -> impl Strategy<Value = CommandSpecification> {
    (
        any::<String>(),
        vec(any::<String>(), 0..6),
        btree_map("[A-Z]{1,8}", any::<String>(), 0..4),
        option::of("[a-z]{1,8}(/[a-z]{1,8}){0,3}".prop_map(PathBuf::from)),
    )
        .prop_map(
            |(program, arguments, environment, working_directory)| {
                CommandSpecification {
                    program,
                    arguments,
                    environment,
                    working_directory,
                }
            },
        )
}

proptest! {
    #[test]
    fn test_add_project_folders_property_only_names_the_folders_first(
        command in any_command(),
        project_folders in vec("[a-zA-Z0-9 é中/._=-]{1,30}", 0..5),
    ) {
        let with_folders = add_project_folders(&command, &project_folders);

        let mut expected_arguments = Vec::new();
        for project_folder in &project_folders {
            expected_arguments
                .push(format!("{PROJECT_FOLDER_OPTION}{project_folder}"));
        }
        expected_arguments.extend_from_slice(&command.arguments);
        let expected = CommandSpecification {
            arguments: expected_arguments,
            ..command
        };
        prop_assert_eq!(with_folders, expected);
    }
}
