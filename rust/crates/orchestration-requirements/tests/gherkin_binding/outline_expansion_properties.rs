use orchestration_requirements::feature_model::{Scenario, StepKind};
use orchestration_requirements::feature_parsing::{
    FeatureParseError, ParseProblem, parse_feature,
};
use proptest::collection::{btree_set, vec};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::feature_strategies::{
    GENERATED_FILE_LABEL, NAME_PATTERN, TAG_PATTERN, every_scenario,
    join_lines, parsed,
};

const HEADER_PATTERN: &str = "[a-z]{1,6}";
const VALUE_PATTERN: &str = "([a-z0-9]([a-z0-9 ]{0,8}[a-z0-9])?)?";
const WORD_PATTERN: &str = "[a-z]{1,6}";
const LARGEST_HEADER_COUNT: usize = 3;
const LARGEST_ROW_COUNT: usize = 4;
const LARGEST_STEP_COUNT: usize = 3;
const LARGEST_PIECE_COUNT: usize = 4;

const JOB_OUTLINE: &str = "\
Feature: Jobs
  Rule: A job repeats
    @server
    Scenario Outline: A job starts at each time
      Given the job repeating <schedule>
        | schedule   | time   |
        | <schedule> | <next> |
      Then a run starts at <next>

      Examples:
        | schedule   | next  |
        | every hour | 10:15 |
        | every day  | 02:00 |
";

#[derive(Clone, Debug)]
enum TemplatePiece {
    Word(String),
    Placeholder(Index),
}

#[derive(Clone, Debug)]
struct OutlineSample {
    name: String,
    tag: String,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    step_templates: Vec<Vec<TemplatePiece>>,
    table_template: Vec<TemplatePiece>,
}

fn template_piece() -> impl Strategy<Value = TemplatePiece> {
    prop_oneof![
        WORD_PATTERN.prop_map(TemplatePiece::Word),
        any::<Index>().prop_map(TemplatePiece::Placeholder),
    ]
}

fn outline_sample() -> impl Strategy<Value = OutlineSample> {
    btree_set(HEADER_PATTERN, 1..=LARGEST_HEADER_COUNT)
        .prop_flat_map(|header_set| {
            let headers: Vec<String> = header_set.into_iter().collect();
            let header_count = headers.len();
            (
                NAME_PATTERN,
                TAG_PATTERN,
                Just(headers),
                vec(vec(VALUE_PATTERN, header_count), 1..=LARGEST_ROW_COUNT),
                vec(
                    vec(template_piece(), 1..=LARGEST_PIECE_COUNT),
                    1..=LARGEST_STEP_COUNT,
                ),
                vec(template_piece(), 1..=LARGEST_PIECE_COUNT),
            )
        })
        .prop_map(
            |(name, tag, headers, rows, step_templates, table_template)| {
                OutlineSample {
                    name,
                    tag,
                    headers,
                    rows,
                    step_templates,
                    table_template,
                }
            },
        )
}

fn placeholders_of(headers: &[String]) -> Vec<String> {
    let mut placeholders = Vec::new();
    for header in headers {
        placeholders.push(format!("<{header}>"));
    }
    placeholders
}

fn fill_template(pieces: &[TemplatePiece], values: &[String]) -> Vec<String> {
    let mut filled = Vec::new();
    for piece in pieces {
        match piece {
            TemplatePiece::Word(word) => filled.push(word.clone()),
            TemplatePiece::Placeholder(index) => {
                filled.push(values[index.index(values.len())].clone());
            }
        }
    }
    filled
}

fn render_outline(sample: &OutlineSample) -> String {
    let placeholders = placeholders_of(&sample.headers);
    let mut lines = vec![
        "Feature: F".to_owned(),
        "  Rule: R".to_owned(),
        format!("    {}", sample.tag),
        format!("    Scenario Outline: {}", sample.name),
    ];
    for (index, template) in sample.step_templates.iter().enumerate() {
        let step_text = fill_template(template, &placeholders).join(" ");
        lines.push(format!("      Given {step_text}"));
        if index == 0 {
            let cells = fill_template(&sample.table_template, &placeholders);
            lines.push(format!("        | {} |", cells.join(" | ")));
        }
    }
    lines.push(String::new());
    lines.push("      Examples:".to_owned());
    lines.push(format!("        | {} |", sample.headers.join(" | ")));
    for row in &sample.rows {
        lines.push(format!("        | {} |", row.join(" | ")));
    }
    join_lines(&lines)
}

fn expanded_scenarios(
    sample: &OutlineSample,
) -> Result<Vec<Scenario>, TestCaseError> {
    let feature = parsed(&render_outline(sample))?;
    Ok(every_scenario(&feature).into_iter().cloned().collect())
}

#[test]
fn an_outline_expands_into_one_scenario_per_example_row()
-> Result<(), FeatureParseError> {
    let feature = parse_feature(JOB_OUTLINE, GENERATED_FILE_LABEL)?;

    let scenarios = &feature.rules[0].scenarios;
    assert_eq!(scenarios.len(), 2);
    assert_eq!(
        scenarios[0].name,
        "A job starts at each time (every hour, 10:15)"
    );
    assert_eq!(
        scenarios[1].name,
        "A job starts at each time (every day, 02:00)"
    );
    assert_eq!(scenarios[1].tags, vec!["@server"]);
    assert_eq!(scenarios[1].line, 4);
    assert_eq!(scenarios[1].steps[0].kind, StepKind::Given);
    assert_eq!(scenarios[1].steps[0].text, "the job repeating every day");
    assert_eq!(scenarios[1].steps[0].table[1], vec!["every day", "02:00"]);
    assert_eq!(scenarios[1].steps[1].text, "a run starts at 02:00");
    Ok(())
}

#[test]
fn an_outline_without_example_rows_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario Outline: S\n      \
                Given <a>\n      Examples:\n        | a |\n";

    let problem = parse_feature(text, GENERATED_FILE_LABEL)
        .err()
        .map(|error| (error.line, error.problem));

    assert_eq!(problem, Some((3, ParseProblem::OutlineWithoutExamples)));
}

#[test]
fn an_example_row_of_another_width_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario Outline: S\n      \
                Given <a>\n      Examples:\n        | a |\n        \
                | 1 | 2 |\n";

    let problem = parse_feature(text, GENERATED_FILE_LABEL)
        .err()
        .map(|error| (error.line, error.problem));

    let refusal = ParseProblem::UnevenTableRow {
        expected: 1,
        found: 2,
    };
    assert_eq!(problem, Some((7, refusal)));
}

proptest! {
    #[test]
    fn test_expand_outline_property_one_scenario_per_example_row(
        sample in outline_sample(),
    ) {
        let scenarios = expanded_scenarios(&sample)?;

        prop_assert_eq!(scenarios.len(), sample.rows.len());
        for scenario in &scenarios {
            prop_assert_eq!(&scenario.tags, &vec![sample.tag.clone()]);
            prop_assert_eq!(scenario.line, 4);
        }
    }

    #[test]
    fn test_expand_outline_property_names_end_with_the_row_values(
        sample in outline_sample(),
    ) {
        let scenarios = expanded_scenarios(&sample)?;

        for (scenario, row) in scenarios.iter().zip(&sample.rows) {
            let expected = format!("{} ({})", sample.name, row.join(", "));
            prop_assert_eq!(&scenario.name, &expected);
        }
    }

    #[test]
    fn test_expand_outline_property_step_texts_take_the_row_values(
        sample in outline_sample(),
    ) {
        let scenarios = expanded_scenarios(&sample)?;

        for (scenario, row) in scenarios.iter().zip(&sample.rows) {
            for (step, template) in
                scenario.steps.iter().zip(&sample.step_templates)
            {
                let expected = fill_template(template, row).join(" ");
                prop_assert_eq!(&step.text, &expected);
                for header in &sample.headers {
                    let placeholder = format!("<{header}>");
                    prop_assert!(!step.text.contains(&placeholder));
                }
            }
        }
    }

    #[test]
    fn test_expand_outline_property_table_cells_take_the_row_values(
        sample in outline_sample(),
    ) {
        let scenarios = expanded_scenarios(&sample)?;

        for (scenario, row) in scenarios.iter().zip(&sample.rows) {
            let expected = fill_template(&sample.table_template, row);
            prop_assert_eq!(&scenario.steps[0].table, &vec![expected]);
        }
    }
}
