use proptest::prelude::*;
use proptest::sample::{Index, select};
use proptest::test_runner::TestCaseError;
use serde_json::Value;

use crate::support::command_handler_properties::command_shapes::CommandShape;
use crate::support::command_handler_properties::handler_desk::{
    INVALID_ARGUMENTS_START, NO_ACCOUNT_KIND, NO_ACCOUNT_PROBLEM,
    read_error_kind, read_problem, read_reply_problem, shared_fresh_device,
};

const STRAY_FIELD_PATTERN: &str = "[a-z_]{1,16}";
const COMMAND_FIELD: &str = "command";
const UNKNOWN_COMMAND_START: &str = "unknown command";

pub fn shape_strategy(
    shapes: &'static [CommandShape],
) -> impl Strategy<Value = CommandShape> {
    select(shapes)
}

pub fn stray_field_strategy<Field>(
    fields: &'static [(&'static str, Field)],
) -> impl Strategy<Value = String> {
    STRAY_FIELD_PATTERN.prop_filter(
        "a field the command lacks",
        move |field| {
            let is_known = fields.iter().any(|(known, _)| known == field);
            field != COMMAND_FIELD && !is_known
        },
    )
}

pub fn shape_with_stray_field(
    shapes: &'static [CommandShape],
) -> impl Strategy<Value = (CommandShape, String)> {
    select(shapes).prop_flat_map(|shape| {
        (Just(shape), stray_field_strategy(shape.fields))
    })
}

pub fn check_no_account_is_named(
    shape: CommandShape,
) -> Result<(), TestCaseError> {
    let device = shared_fresh_device()?;

    let reply = device.send(&shape.build_command());

    prop_assert_eq!(read_reply_problem(&reply), NO_ACCOUNT_PROBLEM);
    prop_assert_eq!(read_error_kind(&reply), Some(NO_ACCOUNT_KIND));
    Ok(())
}

fn expected_refusal_start(command_name: &str) -> String {
    format!("{INVALID_ARGUMENTS_START} {command_name}:")
}

pub fn check_arguments_are_refused(
    command_name: &str,
    command: &Value,
    expected_text: &str,
) -> Result<(), TestCaseError> {
    let problem = run_on_fresh_device(command)?;

    let expected_start = expected_refusal_start(command_name);
    prop_assert!(problem.starts_with(&expected_start), "{}", problem);
    prop_assert!(problem.contains(expected_text), "{}", problem);
    Ok(())
}

pub fn check_dropped_field_is_refused(
    command_name: &str,
    mut command: Value,
    dropped_field: &str,
) -> Result<(), TestCaseError> {
    if let Some(fields) = command.as_object_mut() {
        fields.remove(dropped_field);
    }

    let missing_text = format!("missing field `{dropped_field}`");
    check_arguments_are_refused(command_name, &command, &missing_text)
}

pub fn run_on_fresh_device(command: &Value) -> Result<String, TestCaseError> {
    let device = shared_fresh_device()?;
    Ok(read_problem(device.run(command)))
}

pub fn dart_command_strategy(
    shapes: &'static [CommandShape],
) -> impl Strategy<Value = Value> {
    let with_absent_options = CommandShape::build_command_with_absent_options;
    prop_oneof![
        select(shapes).prop_map(CommandShape::build_command),
        select(shapes).prop_map(with_absent_options),
    ]
}

pub fn check_dart_command_is_accepted(
    command: &Value,
) -> Result<(), TestCaseError> {
    let problem = run_on_fresh_device(command)?;

    prop_assert!(!problem.starts_with(INVALID_ARGUMENTS_START), "{}", problem);
    prop_assert!(!problem.starts_with(UNKNOWN_COMMAND_START), "{}", problem);
    Ok(())
}

pub fn check_missing_field_is_refused(
    shape: CommandShape,
    chosen: Index,
) -> Result<(), TestCaseError> {
    let required_fields = shape.list_required_fields();
    if required_fields.is_empty() {
        return Ok(());
    }
    let dropped_field = required_fields[chosen.index(required_fields.len())];
    check_dropped_field_is_refused(
        shape.name,
        shape.build_command(),
        dropped_field,
    )
}

pub fn check_stray_field_is_refused(
    shape: CommandShape,
    stray_field: &str,
    stray_value: Value,
) -> Result<(), TestCaseError> {
    let mut command = shape.build_command();
    command[stray_field] = stray_value;

    let unknown_text = format!("unknown field `{stray_field}`");
    check_arguments_are_refused(shape.name, &command, &unknown_text)
}

pub fn check_mistyped_field_is_refused(
    shape: CommandShape,
    chosen: Index,
) -> Result<(), TestCaseError> {
    if shape.fields.is_empty() {
        return Ok(());
    }
    let (field, value) = shape.fields[chosen.index(shape.fields.len())];
    let mut command = shape.build_command();
    command[field] = value.build_mistyped();

    let problem = run_on_fresh_device(&command)?;

    let expected_start = expected_refusal_start(shape.name);
    prop_assert!(problem.starts_with(&expected_start), "{}", problem);
    Ok(())
}
