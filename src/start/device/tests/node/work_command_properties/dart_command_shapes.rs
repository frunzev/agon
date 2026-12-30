use proptest::prelude::*;
use proptest::sample::{Index, select};
use serde_json::{Value, json};

use crate::support::command_handler_properties::handler_desk::NO_ACCOUNT_PROBLEM;
use crate::support::command_handler_properties::shape_checks::{
    check_arguments_are_refused, check_dropped_field_is_refused,
    run_on_fresh_device, stray_field_strategy,
};

const SAMPLE_IDENTIFIER: &str = "00000000-0000-0000-0000-0000000000b7";
const SAMPLE_DEVICE_IDENTIFIER: &str = "device-sample";
const SAMPLE_TEXT: &str = "sample";
const COMMAND_FIELD: &str = "command";

#[derive(Clone, Copy, Debug)]
pub enum DartField {
    Identifier,
    DeviceIdentifier,
    Text,
    TaskArguments,
    TaskStart,
    Schedule,
    Availability,
    EmptyList,
    Workflow,
}

#[derive(Clone, Copy, Debug)]
pub struct DartShape {
    pub name: &'static str,
    pub fields: &'static [(&'static str, DartField)],
}

impl DartField {
    fn build_sample(self) -> Value {
        match self {
            Self::Identifier => json!(SAMPLE_IDENTIFIER),
            Self::DeviceIdentifier => json!(SAMPLE_DEVICE_IDENTIFIER),
            Self::Text => json!(SAMPLE_TEXT),
            Self::TaskArguments => build_task_arguments(),
            Self::TaskStart => json!("later"),
            Self::Schedule => json!({ "every": "hour", "minute": 5 }),
            Self::Availability => json!({ "kind": "all_workspaces" }),
            Self::EmptyList => json!([]),
            Self::Workflow => json!({
                "id": SAMPLE_IDENTIFIER,
                "name": "release",
                "availability": { "kind": "all_workspaces" },
                "agents": [],
                "connections": [],
                "signature": null,
            }),
        }
    }
}

fn build_task_arguments() -> Value {
    json!({
        "workspace_id": SAMPLE_IDENTIFIER,
        "project_id": SAMPLE_IDENTIFIER,
        "title": "Ship release 2.4",
        "details": SAMPLE_TEXT,
        "doer": { "kind": "one_agent", "agent": "claude_code" },
        "runs_on": { "kind": "any_free_runner" },
        "agent_place": "local_process",
        "skills": [],
        "uses_automatic_skills": true,
        "approval_policy": null,
    })
}

impl DartShape {
    pub fn build_command(self) -> Value {
        let mut command = json!({});
        command[COMMAND_FIELD] = json!(self.name);
        for (field, value) in self.fields {
            command[*field] = value.build_sample();
        }
        command
    }
}

pub fn shape_with_stray_field(
    shapes: &'static [DartShape],
) -> impl Strategy<Value = (DartShape, String)> {
    select(shapes).prop_flat_map(|shape| {
        (Just(shape), stray_field_strategy(shape.fields))
    })
}

pub fn check_dart_shape_reaches_the_handler(
    shape: DartShape,
) -> Result<(), TestCaseError> {
    let problem = run_on_fresh_device(&shape.build_command())?;

    prop_assert_eq!(problem, NO_ACCOUNT_PROBLEM);
    Ok(())
}

pub fn check_missing_field_is_refused(
    shape: DartShape,
    chosen: Index,
) -> Result<(), TestCaseError> {
    if shape.fields.is_empty() {
        return check_dart_shape_reaches_the_handler(shape);
    }
    let (dropped_field, _) = shape.fields[chosen.index(shape.fields.len())];
    check_dropped_field_is_refused(
        shape.name,
        shape.build_command(),
        dropped_field,
    )
}

pub fn check_stray_field_is_refused(
    shape: DartShape,
    stray_field: &str,
) -> Result<(), TestCaseError> {
    let mut command = shape.build_command();
    command[stray_field] = json!(SAMPLE_TEXT);

    let unknown_text = format!("unknown field `{stray_field}`");
    check_arguments_are_refused(shape.name, &command, &unknown_text)
}
