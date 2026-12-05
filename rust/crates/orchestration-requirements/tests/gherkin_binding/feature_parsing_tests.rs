use orchestration_requirements::feature_model::{
    Feature, Rule, Scenario, Step, StepKind,
};
use orchestration_requirements::feature_parsing::{
    FeatureParseError, ParseProblem, parse_feature,
};

const FILE_LABEL: &str = "requirements/sample.feature";

const SAMPLE_FEATURE: &str = "\
Feature: Runners
  A user pairs runners.

  Rule: A user can connect many runners

    @server @runner
    Scenario: Pairing another runner keeps the paired ones
      Given the runner \"office-pc\" is paired
      When the user pairs the runner \"home-pc\"
      Then the paired runners are:
        | runner    |
        | office-pc |
        | home-pc   |
      And nothing else is paired
      But the old runner stays
";

fn problem_of(text: &str) -> Option<(usize, ParseProblem)> {
    parse_feature(text, FILE_LABEL)
        .err()
        .map(|error| (error.line, error.problem))
}

fn step(kind: StepKind, text: &str) -> Step {
    Step {
        kind,
        text: text.to_owned(),
        table: Vec::new(),
    }
}

#[test]
fn a_feature_parses_into_rules_scenarios_steps_and_tables()
-> Result<(), FeatureParseError> {
    let feature = parse_feature(SAMPLE_FEATURE, FILE_LABEL)?;

    let paired_runners = Step {
        kind: StepKind::Then,
        text: "the paired runners are:".to_owned(),
        table: vec![
            vec!["runner".to_owned()],
            vec!["office-pc".to_owned()],
            vec!["home-pc".to_owned()],
        ],
    };
    let expected = Feature {
        name: "Runners".to_owned(),
        rules: vec![Rule {
            name: "A user can connect many runners".to_owned(),
            scenarios: vec![Scenario {
                name: "Pairing another runner keeps the paired ones"
                    .to_owned(),
                tags: vec!["@server".to_owned(), "@runner".to_owned()],
                steps: vec![
                    step(
                        StepKind::Given,
                        "the runner \"office-pc\" is paired",
                    ),
                    step(
                        StepKind::When,
                        "the user pairs the runner \"home-pc\"",
                    ),
                    paired_runners,
                    step(StepKind::Then, "nothing else is paired"),
                    step(StepKind::Then, "the old runner stays"),
                ],
                line: 7,
            }],
        }],
    };
    assert_eq!(feature, expected);
    Ok(())
}

#[test]
fn tags_on_several_lines_all_reach_the_scenario()
-> Result<(), FeatureParseError> {
    let text = "Feature: F\n  Rule: R\n    @a\n    @b @c\n\n    \
                Scenario: S\n      Given x\n";

    let feature = parse_feature(text, FILE_LABEL)?;

    let tags = &feature.rules[0].scenarios[0].tags;
    assert_eq!(tags, &vec!["@a", "@b", "@c"]);
    Ok(())
}

#[test]
fn an_empty_text_has_no_feature() {
    assert_eq!(problem_of(""), Some((1, ParseProblem::MissingFeature)));
    assert_eq!(
        problem_of("\n  \n"),
        Some((1, ParseProblem::MissingFeature))
    );
}

#[test]
fn a_step_outside_a_scenario_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Given x\n";

    let expected = ParseProblem::UnexpectedLine {
        text: "Given x".to_owned(),
    };
    assert_eq!(problem_of(text), Some((3, expected)));
}

#[test]
fn a_scenario_outside_a_rule_is_refused() {
    let text = "Feature: F\n  Scenario: S\n    Given x\n";

    let expected = ParseProblem::UnexpectedLine {
        text: "Scenario: S".to_owned(),
    };
    assert_eq!(problem_of(text), Some((2, expected)));
}

#[test]
fn a_rule_before_the_feature_is_refused() {
    let expected = ParseProblem::UnexpectedLine {
        text: "Rule: R".to_owned(),
    };
    assert_eq!(problem_of("Rule: R\n"), Some((1, expected)));
}

#[test]
fn a_second_feature_line_is_refused() {
    let expected = ParseProblem::UnexpectedLine {
        text: "Feature: G".to_owned(),
    };
    assert_eq!(problem_of("Feature: F\nFeature: G\n"), Some((2, expected)));
}

#[test]
fn a_description_line_after_a_rule_is_refused() {
    let text = "Feature: F\n  Rule: R\n  some words\n";

    let expected = ParseProblem::UnexpectedLine {
        text: "some words".to_owned(),
    };
    assert_eq!(problem_of(text), Some((3, expected)));
}

#[test]
fn and_as_the_first_step_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario: S\n      And x\n";

    let expected = Some((4, ParseProblem::ContinuationWithoutStep));
    assert_eq!(problem_of(text), expected);
}

#[test]
fn a_table_row_of_another_width_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n\
                | a | b |\n| c |\n";

    let expected = ParseProblem::UnevenTableRow {
        expected: 2,
        found: 1,
    };
    assert_eq!(problem_of(text), Some((6, expected)));
}

#[test]
fn a_table_row_outside_a_step_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario: S\n      | a |\n";

    let expected = ParseProblem::UnexpectedLine {
        text: "| a |".to_owned(),
    };
    assert_eq!(problem_of(text), Some((4, expected)));
}

#[test]
fn a_scenario_without_steps_is_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario: S\n  Rule: T\n";

    let expected = Some((3, ParseProblem::ScenarioWithoutSteps));
    assert_eq!(problem_of(text), expected);
}

#[test]
fn tags_before_a_rule_are_refused() {
    let text = "Feature: F\n  @a\n  Rule: R\n";

    let expected = Some((2, ParseProblem::TagsWithoutScenario));
    assert_eq!(problem_of(text), expected);
}

#[test]
fn tags_at_the_end_are_refused() {
    let text =
        "Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n    @a\n";

    let expected = Some((5, ParseProblem::TagsWithoutScenario));
    assert_eq!(problem_of(text), expected);
}

#[test]
fn examples_under_a_plain_scenario_are_refused() {
    let text = "Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n\
                Examples:\n";

    let expected = ParseProblem::UnexpectedLine {
        text: "Examples:".to_owned(),
    };
    assert_eq!(problem_of(text), Some((5, expected)));
}

#[test]
fn the_error_names_the_file_and_the_line() {
    let text = "Feature: F\n  Rule: R\n  nonsense line here\n";

    let error = parse_feature(text, FILE_LABEL)
        .err()
        .map(|error| error.to_string());

    let expected = "requirements/sample.feature:3: unexpected line: \
                    nonsense line here";
    assert_eq!(error.as_deref(), Some(expected));
}
