use proptest::prelude::*;
use proptest::sample::select;

use super::computer_parts::{
    COMPUTER_PARTS, DRIVER_OPENING, SERVICE_LOOKUP, list_doorways,
};
use super::guarded_command::GuardedCommand;
use super::guarded_folders::{prepare_folders, to_case_error};

const REACH_CASES: u32 = 12;
const SERVICES_AN_AGENT_NEEDS: [&str; 5] = [
    "com.apple.SecurityServer",
    "com.apple.trustd.agent",
    "com.apple.cfprefsd.agent",
    "com.apple.system.opendirectoryd.libinfo",
    "com.apple.system.notification_center",
];

fn guard_agent(
    home_name: &str,
    git_directory_count: usize,
) -> Result<GuardedCommand, TestCaseError> {
    let folders = prepare_folders(home_name, git_directory_count)
        .map_err(to_case_error)?;
    folders.guard_program(&folders.program.display().to_string())
}

fn any_harmless_service() -> impl Strategy<Value = String> {
    prop_oneof![
        select(SERVICES_AN_AGENT_NEEDS.to_vec()).prop_map(str::to_owned),
        "com[.]example[.][a-z]{1,12}",
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REACH_CASES))]

    #[test]
    fn test_guard_local_process_property_no_part_of_the_computer_is_in_reach(
        part in select(COMPUTER_PARTS.to_vec()),
        home_name in "[a-z]{1,8}",
        git_directory_count in 0_usize..3,
    ) {
        let guarded = guard_agent(&home_name, git_directory_count)?;

        for doorway in part.doorways {
            let is_in_reach =
                guarded.can_reach(doorway.operation, doorway.name);
            prop_assert!(!is_in_reach, "{:?}", doorway);
        }
    }

    #[test]
    fn test_guard_local_process_property_a_side_name_is_refused_as_well(
        doorway in select(list_doorways(SERVICE_LOOKUP)),
        side_name in "[.][a-z]{1,10}",
    ) {
        let guarded = guard_agent("home", 0)?;

        let service = format!("{}{side_name}", doorway.name);
        prop_assert!(!guarded.can_reach(SERVICE_LOOKUP, &service));
    }

    #[test]
    fn test_guard_local_process_property_services_an_agent_needs_stay(
        service in any_harmless_service(),
        git_directory_count in 0_usize..3,
    ) {
        let guarded = guard_agent("home", git_directory_count)?;

        prop_assert!(guarded.can_reach(SERVICE_LOOKUP, &service));
    }

    #[test]
    fn test_guard_local_process_property_only_input_drivers_are_refused(
        ending in "[A-Z][A-Za-z]{0,20}",
        other_driver in "IO(Surface|Accelerator)[A-Za-z]{0,10}",
    ) {
        let guarded = guard_agent("home", 0)?;

        let input_driver = format!("IOHID{ending}");
        prop_assert!(!guarded.can_reach(DRIVER_OPENING, &input_driver));
        prop_assert!(guarded.can_reach(DRIVER_OPENING, &other_driver));
    }
}
