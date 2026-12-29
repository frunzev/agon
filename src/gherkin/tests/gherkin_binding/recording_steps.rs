use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

const MISSING_NUMBER: &str = "the step captured no number";
const MISSING_TEXT: &str = "the step captured no text";
const MISSING_TABLE: &str = "the step has no table";

#[derive(Debug, Default)]
pub struct RecordingWorld {
    pub records: Vec<String>,
    pub tables: Vec<DataTable>,
}

fn record_number(
    world: &mut RecordingWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let number = captures.numbers.first().ok_or(MISSING_NUMBER)?;
    world.records.push(number.to_string());
    Ok(())
}

fn record_text(
    world: &mut RecordingWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captures.texts.first().ok_or(MISSING_TEXT)?;
    world.records.push(text.clone());
    Ok(())
}

fn record_table(
    world: &mut RecordingWorld,
    _captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    if table.is_empty() {
        return Err(MISSING_TABLE.to_owned());
    }
    world.tables.push(table.clone());
    Ok(())
}

fn refuse_number(
    _world: &mut RecordingWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let number = captures.numbers.first().ok_or(MISSING_NUMBER)?;
    Err(format!("refused {number}"))
}

fn require_fresh_world(
    world: &mut RecordingWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if !world.records.is_empty() {
        return Err("the world was used before".to_owned());
    }
    world.records.push("used".to_owned());
    Ok(())
}

pub const STEPS: &[StepDefinition<RecordingWorld>] = &[
    StepDefinition {
        pattern: "step {int} records",
        handler: record_number,
    },
    StepDefinition {
        pattern: "the text {string} is recorded",
        handler: record_text,
    },
    StepDefinition {
        pattern: "the table is recorded",
        handler: record_table,
    },
    StepDefinition {
        pattern: "step {int} fails",
        handler: refuse_number,
    },
    StepDefinition {
        pattern: "the world is fresh",
        handler: require_fresh_world,
    },
    StepDefinition {
        pattern: "value {int} is ambiguous",
        handler: record_number,
    },
    StepDefinition {
        pattern: "value {int} is ambiguous",
        handler: record_number,
    },
];
