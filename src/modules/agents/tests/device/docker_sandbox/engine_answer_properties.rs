use std::collections::BTreeMap;

use agon_modules::agents::{CallLimits, call_engine_with_input};
use agon_shared::processes::CommandSpecification;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::support::to_case_error;

const ANSWER_CASES: u32 = 24;
const LONGEST_INPUT: usize = 200_000;
const SHELL: &str = "/bin/sh";

fn describe_warning_program(warned_bytes: usize) -> CommandSpecification {
    let script =
        format!("cat; head -c {warned_bytes} /dev/zero | tr '\\0' w >&2");
    CommandSpecification {
        program: SHELL.to_owned(),
        arguments: vec!["-c".to_owned(), script],
        environment: BTreeMap::new(),
        working_directory: None,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ANSWER_CASES))]

    #[test]
    fn test_call_engine_property_warnings_never_cut_an_answer(
        input in vec(any::<u8>(), 0..LONGEST_INPUT),
        warned_bytes in prop_oneof![0_usize..60_000, 60_000_usize..300_000],
    ) {
        let command = describe_warning_program(warned_bytes);
        let limits = CallLimits::default();
        let runtime = Runtime::new().map_err(to_case_error)?;

        let calling = call_engine_with_input(&command, &input, limits);
        let answer = runtime.block_on(calling).map_err(to_case_error)?;

        prop_assert!(answer == input, "{warned_bytes} bytes were warned");
    }
}
