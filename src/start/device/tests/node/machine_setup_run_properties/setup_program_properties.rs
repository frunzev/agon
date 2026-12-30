use proptest::prelude::*;

use crate::machine_setup_run_properties::setup_request::{
    DrawnMachine, machine_strategy, request_setup, wait_for_approver_words,
};
use crate::machine_setup_run_properties::setup_run::SetupRun;
use crate::support::approver_pairing_properties::approver_desk::PairingEnding;
use crate::support::property_failure::fail;

const SETUP_CASES: u32 = 2;
const PAIRING_ENDINGS: [PairingEnding; 3] = [
    PairingEnding::Approve,
    PairingEnding::Reject,
    PairingEnding::Cancel,
];
const WORDS_PREFIX: &str = "Fingerprint words: ";
const REJECTED_PROBLEM: &str = "setup failed: the pairing ended as rejected\n";
const UNCONFIRMED_PROBLEM: &str =
    "setup failed: the words were not confirmed, nothing was paired\n";
const YES: &str = "yes";
const FAILURE_START: &str = "setup failed: ";

fn check_ending(
    machine: &DrawnMachine,
    ending: PairingEnding,
) -> Result<(), TestCaseError> {
    let requested = request_setup(machine).map_err(fail)?;
    let desk = &requested.desk;
    let code = &requested.session["code"];

    let mut setup = SetupRun::start(&requested.arguments).map_err(fail)?;
    let approver_words = wait_for_approver_words(desk, code).map_err(fail)?;
    let shown_words = setup.read_shown_line().map_err(fail)?;
    desk.end(&desk.approver, ending, code).map_err(fail)?;
    setup.type_line(YES).map_err(fail)?;
    let finished = setup.finish().map_err(fail)?;

    prop_assert_eq!(shown_words, format!("{WORDS_PREFIX}{approver_words}"));
    let role_word = machine.role_word;
    let device_name = &machine.device_name;
    let paired_line = format!("{device_name} is paired as {role_word}.\n");
    let is_approved = matches!(ending, PairingEnding::Approve);
    let is_paired = finished.shown_text.ends_with(&paired_line);
    prop_assert_eq!(is_paired, is_approved, "{:?}", finished);
    prop_assert_eq!(finished.succeeded, is_approved, "{:?}", finished);
    let expected_problem = if is_approved { "" } else { REJECTED_PROBLEM };
    prop_assert_eq!(finished.problem_text, expected_problem);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SETUP_CASES))]

    #[test]
    fn test_set_up_machine_property_only_an_approval_pairs_the_machine(
        machine in machine_strategy(),
        endings in Just(PAIRING_ENDINGS).prop_shuffle(),
    ) {
        for ending in endings {
            check_ending(&machine, ending)?;
        }
    }

    #[test]
    fn test_set_up_machine_property_without_a_yes_nothing_is_paired(
        machine in machine_strategy(),
        answer in "[a-zA-Z]{0,4}",
    ) {
        prop_assume!(answer != YES);
        let requested = request_setup(&machine).map_err(fail)?;
        let desk = &requested.desk;
        let code = &requested.session["code"];

        let mut setup =
            SetupRun::start(&requested.arguments).map_err(fail)?;
        wait_for_approver_words(desk, code).map_err(fail)?;
        desk.approve(&desk.approver, code).map_err(fail)?;
        setup.type_line(&answer).map_err(fail)?;
        let finished = setup.finish().map_err(fail)?;

        prop_assert!(!finished.succeeded, "{:?}", finished);
        prop_assert_eq!(finished.problem_text, UNCONFIRMED_PROBLEM);
    }

    #[test]
    fn test_set_up_machine_property_a_lost_server_ends_the_setup(
        machine in machine_strategy(),
    ) {
        let requested = request_setup(&machine).map_err(fail)?;

        let mut setup =
            SetupRun::start(&requested.arguments).map_err(fail)?;
        let code = &requested.session["code"];
        wait_for_approver_words(&requested.desk, code).map_err(fail)?;
        setup.read_shown_line().map_err(fail)?;
        setup.type_line(YES).map_err(fail)?;
        drop(requested.desk);
        let finished = setup.finish().map_err(fail)?;

        prop_assert!(!finished.succeeded, "{:?}", finished);
        let has_problem = finished.problem_text.starts_with(FAILURE_START);
        prop_assert!(has_problem, "{:?}", finished);
        let claims_pairing = finished.shown_text.contains("is paired as");
        prop_assert!(!claims_pairing, "{:?}", finished);
    }
}
