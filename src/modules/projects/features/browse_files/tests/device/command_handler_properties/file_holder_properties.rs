use proptest::prelude::*;

use crate::browse_files::device::command_handler_properties::file_questions::{
    ADDRESS_PATTERN, OwnRunner, file_command_strategy, file_question,
};
use crate::support::command_handler_properties::handler_desk::{
    HANDLER_CASES, uuid_text_strategy,
};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDLER_CASES))]

    #[test]
    fn test_ask_holder_for_files_property_own_copy_refusal_is_steady(
        command in file_command_strategy(),
        repeat_count in 2_usize..4,
    ) {
        let own = OwnRunner::find()?;
        let device = &own.prepared.device;
        let question = file_question(
            command,
            &own.prepared.project_id,
            &own.project_address,
            &own.device_id,
        );
        let first = device.run(&question);

        for _ in 1..repeat_count {
            prop_assert_eq!(device.run(&question), first.clone());
        }
        prop_assert!(first.is_err());
    }

    #[test]
    fn test_ask_holder_for_files_property_own_copy_checks_the_project(
        command in file_command_strategy(),
        address in ADDRESS_PATTERN,
    ) {
        let own = OwnRunner::find()?;

        let problem = own.read_refusal(&file_question(
            command,
            &own.prepared.project_id,
            &address,
            &own.device_id,
        ));

        let expected =
            format!("the repository {address} is not part of the project");
        prop_assert_eq!(problem, expected);
    }

    #[test]
    fn test_ask_holder_for_files_property_own_copy_needs_a_known_project(
        command in file_command_strategy(),
        project_id in uuid_text_strategy(),
    ) {
        let own = OwnRunner::find()?;

        let problem = own.read_refusal(&file_question(
            command,
            &project_id,
            &own.project_address,
            &own.device_id,
        ));

        let expected = format!("project {project_id} was not found");
        prop_assert_eq!(problem, expected);
    }
}
