use proptest::prelude::*;
use serde_json::json;

use crate::support::command_handler_properties::command_shapes::CommandShape;
use crate::support::command_handler_properties::handler_desk::{
    HANDLER_CASES, NOT_A_RUNNER_PROBLEM, read_own_device_id, shared_workspace,
};
use crate::support::command_handler_properties::name_checks::{
    check_dart_names_are_known_once, check_names_are_snake_case,
};
use crate::support::command_handler_properties::shape_checks::{
    check_dart_command_is_accepted, check_missing_field_is_refused,
    check_mistyped_field_is_refused, check_no_account_is_named,
    check_stray_field_is_refused, dart_command_strategy, shape_strategy,
    shape_with_stray_field,
};
use crate::support::command_strategies::arbitrary_json;
use crate::support::property_failure::fail;
use crate::use_terminal::device::command_handler_properties::terminal_shapes::TERMINAL_SHAPES;

const OPENING_SHAPE_COUNT: usize = 2;
const LARGEST_SIDE: u16 = 1000;
const WRONG_SIZE_PROBLEM: &str = "a terminal has 1 to 1000 columns and rows";
const CLOSED_PROBLEM: &str = "the terminal is closed";

fn opening_shape_strategy() -> impl Strategy<Value = CommandShape> {
    prop::sample::select(TERMINAL_SHAPES[..OPENING_SHAPE_COUNT].to_vec())
}

fn using_shape_strategy() -> impl Strategy<Value = CommandShape> {
    let using_end = TERMINAL_SHAPES.len() - 1;
    let using_shapes = &TERMINAL_SHAPES[OPENING_SHAPE_COUNT..using_end];
    prop::sample::select(using_shapes.to_vec())
}

fn wrong_side_strategy() -> impl Strategy<Value = u16> {
    prop_oneof![Just(0), LARGEST_SIDE + 1..=u16::MAX]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDLER_CASES))]

    #[test]
    fn test_terminal_command_names_property_match_the_app(
        _seed in any::<u8>(),
    ) {
        check_dart_names_are_known_once(&TERMINAL_SHAPES)?;
        check_names_are_snake_case(&TERMINAL_SHAPES)?;
    }

    #[test]
    fn test_terminal_command_property_accepts_the_dart_shapes(
        command in dart_command_strategy(&TERMINAL_SHAPES),
    ) {
        check_dart_command_is_accepted(&command)?;
    }

    #[test]
    fn test_terminal_command_property_refuses_a_missing_field(
        shape in shape_strategy(&TERMINAL_SHAPES),
        chosen in any::<prop::sample::Index>(),
    ) {
        check_missing_field_is_refused(shape, chosen)?;
    }

    #[test]
    fn test_terminal_command_property_refuses_a_stray_field_anywhere(
        (shape, stray_field) in shape_with_stray_field(&TERMINAL_SHAPES),
        stray_value in arbitrary_json(),
    ) {
        check_stray_field_is_refused(shape, &stray_field, stray_value)?;
    }

    #[test]
    fn test_terminal_command_property_refuses_a_mistyped_field(
        shape in shape_strategy(&TERMINAL_SHAPES),
        chosen in any::<prop::sample::Index>(),
    ) {
        check_mistyped_field_is_refused(shape, chosen)?;
    }

    #[test]
    fn test_open_terminal_property_no_account_names_its_kind(
        shape in opening_shape_strategy(),
    ) {
        check_no_account_is_named(shape)?;
    }

    #[test]
    fn test_open_terminal_property_wrong_sizes_are_refused(
        side in wrong_side_strategy(),
        is_wide in any::<bool>(),
    ) {
        let device = &shared_workspace()?.device;
        let own_id = read_own_device_id(device).map_err(fail)?;
        let (columns, rows) = if is_wide { (side, 24) } else { (80, side) };

        let refused = device.run(&json!({
            "command": "open_terminal",
            "runner_id": own_id,
            "columns": columns,
            "rows": rows,
        }));

        prop_assert_eq!(refused, Err(WRONG_SIZE_PROBLEM.to_owned()));
    }

    #[test]
    fn test_open_own_shell_property_a_client_without_runner_has_none(
        columns in 1..=LARGEST_SIDE,
        rows in 1..=LARGEST_SIDE,
    ) {
        let device = &shared_workspace()?.device;
        let own_id = read_own_device_id(device).map_err(fail)?;

        let refused = device.run(&json!({
            "command": "open_terminal",
            "runner_id": own_id,
            "columns": columns,
            "rows": rows,
        }));

        prop_assert_eq!(refused, Err(NOT_A_RUNNER_PROBLEM.to_owned()));
    }

    #[test]
    fn test_find_terminal_property_an_unknown_terminal_is_closed(
        shape in using_shape_strategy(),
    ) {
        let device = &shared_workspace()?.device;

        let refused = device.run(&shape.build_command());

        prop_assert_eq!(refused, Err(CLOSED_PROBLEM.to_owned()));
    }
}
