use proptest::strategy::Strategy;
use proptest::test_runner::{Config, TestCaseError, TestRunner};

use crate::support::command_builders::PreparedWorkspace;
use crate::support::folder_checks::prepared_or_panic;

pub type CheckOutcome = Result<(), TestCaseError>;

pub fn check_on_prepared_workspace<Cases: Strategy>(
    case_count: u32,
    cases: &Cases,
    check: impl Fn(&PreparedWorkspace, Cases::Value) -> CheckOutcome,
) {
    let prepared = prepared_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(case_count));
    let outcome = runner.run(cases, |drawn| check(&prepared, drawn));
    assert!(outcome.is_ok(), "{outcome:?}");
}
