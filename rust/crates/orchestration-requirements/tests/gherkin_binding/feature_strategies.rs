use orchestration_requirements::feature_model::{
    DataTable, Feature, Rule, Scenario, Step, StepKind,
};
use orchestration_requirements::feature_parsing::parse_feature;
use proptest::collection::vec;
use proptest::prelude::*;

pub const GENERATED_FILE_LABEL: &str = "requirements/generated.feature";
pub const NAME_PATTERN: &str = "[a-z][a-z ]{0,14}[a-z]";
pub const STEP_TEXT_PATTERN: &str = "[a-z0-9\"][a-z0-9\" ]{0,20}[a-z0-9\"]";
pub const CELL_PATTERN: &str = "([a-z0-9\"]([a-z0-9\" ]{0,6}[a-z0-9\"])?)?";
pub const TAG_PATTERN: &str = "@[a-z]{1,8}";
pub const SCENARIO_INDENT: &str = "    ";
pub const STEP_INDENT: &str = "      ";
pub const TABLE_INDENT: &str = "        ";
const LARGEST_COLUMN_COUNT: usize = 3;
const LARGEST_ROW_COUNT: usize = 3;
const LARGEST_TAG_COUNT: usize = 2;
const LARGEST_STEP_COUNT: usize = 4;
const LARGEST_SCENARIO_COUNT: usize = 3;
const LARGEST_RULE_COUNT: usize = 2;

pub fn step_kind() -> impl Strategy<Value = StepKind> {
    prop_oneof![
        Just(StepKind::Given),
        Just(StepKind::When),
        Just(StepKind::Then),
    ]
}

pub fn data_table() -> impl Strategy<Value = DataTable> {
    (1..=LARGEST_COLUMN_COUNT).prop_flat_map(|column_count| {
        vec(vec(CELL_PATTERN, column_count), 0..=LARGEST_ROW_COUNT)
    })
}

pub fn step() -> impl Strategy<Value = Step> {
    (step_kind(), STEP_TEXT_PATTERN, data_table())
        .prop_map(|(kind, text, table)| Step { kind, text, table })
}

pub fn scenario() -> impl Strategy<Value = Scenario> {
    (
        NAME_PATTERN,
        vec(TAG_PATTERN, 0..=LARGEST_TAG_COUNT),
        vec(step(), 1..=LARGEST_STEP_COUNT),
    )
        .prop_map(|(name, tags, steps)| Scenario {
            name,
            tags,
            steps,
            line: 0,
        })
}

pub fn rule() -> impl Strategy<Value = Rule> {
    (NAME_PATTERN, vec(scenario(), 1..=LARGEST_SCENARIO_COUNT))
        .prop_map(|(name, scenarios)| Rule { name, scenarios })
}

pub fn feature() -> impl Strategy<Value = Feature> {
    (NAME_PATTERN, vec(rule(), 1..=LARGEST_RULE_COUNT))
        .prop_map(|(name, rules)| Feature { name, rules })
}

pub fn step_keyword(kind: StepKind) -> &'static str {
    match kind {
        StepKind::Given => "Given",
        StepKind::When => "When",
        StepKind::Then => "Then",
    }
}

pub fn render_table(table: &DataTable) -> Vec<String> {
    let mut lines = Vec::new();
    for row in table {
        lines.push(format!("{TABLE_INDENT}| {} |", row.join(" | ")));
    }
    lines
}

pub fn render_steps(steps: &[Step]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut previous_kind = None;
    for step in steps {
        let keyword = if previous_kind == Some(step.kind) {
            "And"
        } else {
            step_keyword(step.kind)
        };
        lines.push(format!("{STEP_INDENT}{keyword} {}", step.text));
        lines.extend(render_table(&step.table));
        previous_kind = Some(step.kind);
    }
    lines
}

pub fn render_scenario_lines(scenario: &Scenario) -> Vec<String> {
    let mut lines = vec![String::new()];
    if !scenario.tags.is_empty() {
        let tag_line = scenario.tags.join(" ");
        lines.push(format!("{SCENARIO_INDENT}{tag_line}"));
    }
    lines.push(format!("{SCENARIO_INDENT}Scenario: {}", scenario.name));
    lines.extend(render_steps(&scenario.steps));
    lines
}

pub fn render_scenario(scenario: &Scenario) -> String {
    join_lines(&render_scenario_lines(scenario))
}

pub fn render_feature(feature: &Feature) -> String {
    let mut lines = vec![format!("Feature: {}", feature.name)];
    for rule in &feature.rules {
        lines.push(String::new());
        lines.push(format!("  Rule: {}", rule.name));
        for scenario in &rule.scenarios {
            lines.extend(render_scenario_lines(scenario));
        }
    }
    join_lines(&lines)
}

pub fn without_lines(feature: &Feature) -> Feature {
    let mut rules = Vec::new();
    for rule in &feature.rules {
        let mut scenarios = Vec::new();
        for scenario in &rule.scenarios {
            scenarios.push(Scenario {
                line: 0,
                ..scenario.clone()
            });
        }
        rules.push(Rule {
            name: rule.name.clone(),
            scenarios,
        });
    }
    Feature {
        name: feature.name.clone(),
        rules,
    }
}

pub fn every_scenario(feature: &Feature) -> Vec<&Scenario> {
    let mut scenarios = Vec::new();
    for rule in &feature.rules {
        for scenario in &rule.scenarios {
            scenarios.push(scenario);
        }
    }
    scenarios
}

pub fn parsed(text: &str) -> Result<Feature, TestCaseError> {
    parse_feature(text, GENERATED_FILE_LABEL)
        .map_err(|error| TestCaseError::fail(error.to_string()))
}

pub fn text_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for line in text.lines() {
        lines.push(line.to_owned());
    }
    lines
}

pub fn join_lines(lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

pub fn positions_starting_with(lines: &[String], prefix: &str) -> Vec<usize> {
    let mut positions = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.trim().starts_with(prefix) {
            positions.push(index);
        }
    }
    positions
}

pub fn insertion_points_after_the_feature_line(
    lines: &[String],
) -> Vec<usize> {
    let mut points = Vec::new();
    for index in 1..=lines.len() {
        let is_after_tags = lines[index - 1].trim().starts_with('@');
        if !is_after_tags {
            points.push(index);
        }
    }
    points
}
