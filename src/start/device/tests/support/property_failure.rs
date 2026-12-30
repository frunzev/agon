use std::fmt::Display;

use proptest::test_runner::TestCaseError;

pub fn fail(error: impl Display) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}
