use orchestration_requirements::feature_model::{Feature, StepKind};
use orchestration_requirements::feature_parsing::{
    ParseProblem, parse_feature,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::feature_strategies::{
    GENERATED_FILE_LABEL, TAG_PATTERN, every_scenario, feature, join_lines,
    parsed, render_feature, render_scenario, scenario, step_keyword,
    step_kind, text_lines,
};

const LARGEST_STEP_COUNT: usize = 6;
const LARGEST_TABLE_WIDTH: usize = 4;
const EMPTY_SCENARIO: &str = "Feature: F\n  Rule: R\n    Scenario: S\n";

fn problem_of(text: &str) -> Option<(usize, ParseProblem)> {
    parse_feature(text, GENERATED_FILE_LABEL)
        .err()
        .map(|error| (error.line, error.problem))
}

fn continuation_word() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just("And"), Just("But")]
}

fn render_row(width: usize) -> String {
    let cells = vec!["cell"; width];
    format!("        | {} |", cells.join(" | "))
}

fn without_steps_of(feature: &Feature, chosen_index: usize) -> Feature {
    let mut emptied_feature = feature.clone();
    let mut scenario_index = 0;
    for rule in &mut emptied_feature.rules {
        for scenario in &mut rule.scenarios {
            if scenario_index == chosen_index {
                scenario.steps = Vec::new();
            }
            scenario_index += 1;
        }
    }
    emptied_feature
}

proptest! {
    #[test]
    fn test_start_examples_property_examples_under_a_plain_scenario_fail(
        generated_scenario in scenario(),
    ) {
        let text = format!(
            "Feature: F\n  Rule: R\n{}      Examples:\n",
            render_scenario(&generated_scenario)
        );
        let line = text_lines(&text).len();

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine {
            text: "Examples:".to_owned(),
        };
        prop_assert_eq!(problem, Some((line, refusal)));
    }

    #[test]
    fn test_add_step_property_and_and_but_take_the_kind_before_them(
        kinds in vec(step_kind(), 1..=LARGEST_STEP_COUNT),
        continuation_words in vec(continuation_word(), LARGEST_STEP_COUNT),
    ) {
        let mut lines = vec![
            "Feature: F".to_owned(),
            "  Rule: R".to_owned(),
            "    Scenario: S".to_owned(),
        ];
        let mut previous_kind = None;
        for (index, kind) in kinds.iter().enumerate() {
            let keyword = if previous_kind == Some(*kind) {
                continuation_words[index]
            } else {
                step_keyword(*kind)
            };
            lines.push(format!("      {keyword} step {index}"));
            previous_kind = Some(*kind);
        }

        let parsed_feature = parsed(&join_lines(&lines))?;

        let mut parsed_kinds: Vec<StepKind> = Vec::new();
        for step in &parsed_feature.rules[0].scenarios[0].steps {
            parsed_kinds.push(step.kind);
        }
        prop_assert_eq!(parsed_kinds, kinds);
    }

    #[test]
    fn test_add_table_row_property_a_row_of_another_width_is_refused(
        first_width in 1..=LARGEST_TABLE_WIDTH,
        second_width in 1..=LARGEST_TABLE_WIDTH,
    ) {
        prop_assume!(first_width != second_width);
        let text = format!(
            "Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n{}\n{}\n",
            render_row(first_width),
            render_row(second_width)
        );

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnevenTableRow {
            expected: first_width,
            found: second_width,
        };
        prop_assert_eq!(problem, Some((6, refusal)));
    }

    #[test]
    fn test_close_scenario_property_a_scenario_without_steps_names_its_line(
        generated_feature in feature(),
        choice in any::<Index>(),
    ) {
        let parsed_feature = parsed(&render_feature(&generated_feature))?;
        let scenarios = every_scenario(&parsed_feature);
        let chosen_index = choice.index(scenarios.len());
        let chosen_line = scenarios[chosen_index].line;
        let emptied_feature =
            without_steps_of(&generated_feature, chosen_index);

        let problem = problem_of(&render_feature(&emptied_feature));

        let expected = (chosen_line, ParseProblem::ScenarioWithoutSteps);
        prop_assert_eq!(problem, Some(expected));
    }

    #[test]
    fn test_finish_property_trailing_tags_are_refused(
        generated_feature in feature(),
        tag in TAG_PATTERN,
    ) {
        let rendered = render_feature(&generated_feature);
        let text = format!("{rendered}    {tag}\n");
        let line = text_lines(&text).len();

        let problem = problem_of(&text);

        let expected = (line, ParseProblem::TagsWithoutScenario);
        prop_assert_eq!(problem, Some(expected));
    }

    #[test]
    fn test_finish_property_blank_text_has_no_feature(
        blank_lines in vec("[ \t]{0,4}", 0..5),
    ) {
        let text = blank_lines.join("\n");

        let problem = problem_of(&text);

        prop_assert_eq!(problem, Some((1, ParseProblem::MissingFeature)));
    }

    #[test]
    fn test_open_scenario_at_property_steps_and_rows_need_a_scenario(
        generated_feature in feature(),
        orphan_line in prop_oneof![
            Just("Given an orphan step".to_owned()),
            Just("| orphan |".to_owned()),
            Just("Examples:".to_owned()),
        ],
    ) {
        let rendered = render_feature(&generated_feature);
        let text = format!("{rendered}\n  Rule: R\n    {orphan_line}\n");
        let line = text_lines(&text).len();

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine { text: orphan_line };
        prop_assert_eq!(problem, Some((line, refusal)));
    }

    #[test]
    fn test_open_scenario_close_property_an_outline_needs_example_rows(
        generated_scenario in scenario(),
        has_examples_line in any::<bool>(),
        header in "[a-z]{1,6}",
    ) {
        let rendered = render_scenario(&generated_scenario)
            .replace("Scenario:", "Scenario Outline:");
        let examples = if has_examples_line {
            format!("      Examples:\n        | {header} |\n")
        } else {
            String::new()
        };
        let text = format!("Feature: F\n  Rule: R\n{rendered}{examples}");
        let tag_line_count = usize::from(!generated_scenario.tags.is_empty());
        let outline_line = 4 + tag_line_count;

        let problem = problem_of(&text);

        let expected = (outline_line, ParseProblem::OutlineWithoutExamples);
        prop_assert_eq!(problem, Some(expected));
    }

    #[test]
    fn test_start_scenario_property_a_scenario_needs_a_rule(
        generated_scenario in scenario(),
        keyword in prop_oneof![Just("Scenario:"), Just("Scenario Outline:")],
    ) {
        let rendered =
            render_scenario(&generated_scenario).replace("Scenario:", keyword);
        let text = format!("Feature: F\n{rendered}");
        let tag_line_count = usize::from(!generated_scenario.tags.is_empty());

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine {
            text: format!("{keyword} {}", generated_scenario.name),
        };
        prop_assert_eq!(problem, Some((3 + tag_line_count, refusal)));
    }

    #[test]
    fn test_add_step_property_a_first_step_cannot_continue_another(
        word in continuation_word(),
        step_text in "[a-z]{1,12}",
    ) {
        let text = format!("{EMPTY_SCENARIO}      {word} {step_text}\n");

        let problem = problem_of(&text);

        let expected = (4, ParseProblem::ContinuationWithoutStep);
        prop_assert_eq!(problem, Some(expected));
    }

    #[test]
    fn test_add_step_property_a_step_after_the_examples_is_refused(
        kind in step_kind(),
        step_text in "[a-z]{1,12}",
    ) {
        let late_step = format!("{} {step_text}", step_keyword(kind));
        let text = format!(
            "Feature: F\n  Rule: R\n    Scenario Outline: S\n      \
             Given x\n      Examples:\n        | a |\n      {late_step}\n"
        );

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine { text: late_step };
        prop_assert_eq!(problem, Some((7, refusal)));
    }

    #[test]
    fn test_add_table_row_property_a_row_before_any_step_is_refused(
        width in 1..=LARGEST_TABLE_WIDTH,
    ) {
        let row = render_row(width);
        let text = format!("{EMPTY_SCENARIO}{row}\n");

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine {
            text: row.trim().to_owned(),
        };
        prop_assert_eq!(problem, Some((4, refusal)));
    }
}
