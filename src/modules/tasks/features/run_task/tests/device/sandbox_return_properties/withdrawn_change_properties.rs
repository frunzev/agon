use proptest::prelude::*;

use super::return_desk::{
    OPEN_FILE, OPEN_TEXT, REPOSITORY, ReturnDesk, StepEnd,
};
use crate::run_task::device::runner::changes::file_change_support::{
    announce_writes, report_done,
};
use crate::support::runner::support::{TestResult, to_case_error};

const WITHDRAWING_CASES: u32 = 6;
const FIRST_CALL: &str = "first-call";
const ARRIVED_FILE: &str = "arrived.txt";

fn withdraw_links(names: &[(String, bool)]) -> TestResult<StepEnd> {
    let mut desk = ReturnDesk::new(&[(OPEN_FILE, OPEN_TEXT)])?;
    desk.begin();
    let announced = format!("{REPOSITORY}/{ARRIVED_FILE}");
    announce_writes(&mut desk.agent, FIRST_CALL, &[announced]);
    for (name, _) in names {
        desk.work(&format!("ln -s /nowhere/outside {name}"));
    }
    desk.work(&format!("echo here > {ARRIVED_FILE}"));
    report_done(&mut desk.agent, FIRST_CALL);
    for (name, is_withdrawn) in names {
        if *is_withdrawn {
            desk.work(&format!("rm {name}"));
        }
    }
    desk.end()
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 2,
        ..ProptestConfig::with_cases(WITHDRAWING_CASES)
    })]

    #[test]
    fn test_sandbox_return_property_only_what_still_stands_is_named(
        withdrawals in prop::collection::vec(any::<bool>(), 1..4),
    ) {
        let mut names = Vec::new();
        for (number, is_withdrawn) in withdrawals.into_iter().enumerate() {
            names.push((format!("link-{number}"), is_withdrawn));
        }

        let end = withdraw_links(&names).map_err(to_case_error)?;

        for (name, is_withdrawn) in names {
            let is_named =
                end.names_left_out(&format!("{REPOSITORY}/{name} "));
            prop_assert_eq!(
                is_named, !is_withdrawn, "{} {}", name, end.describe()
            );
        }
    }
}
