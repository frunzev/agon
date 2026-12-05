use orchestration_requirements::feature_parsing::{
    ParseProblem, parse_feature,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::feature_strategies::{
    CELL_PATTERN, GENERATED_FILE_LABEL, NAME_PATTERN, TAG_PATTERN,
    every_scenario, feature, insertion_points_after_the_feature_line,
    join_lines, parsed, positions_starting_with, render_feature, text_lines,
    without_lines,
};

const BLANK_PATTERN: &str = "[ \t]{0,3}";
const INDENTATION_PATTERN: &str = "[ \t]{0,4}";
const DESCRIPTION_PATTERN: &str = "[a-z][a-z ,.]{0,30}";
const WORDS_PATTERN: &str = "[a-z]{1,8}( [a-z]{1,8}){0,3}";
const INDENTATION_COUNT: usize = 7;

fn problem_of(text: &str) -> Option<(usize, ParseProblem)> {
    parse_feature(text, GENERATED_FILE_LABEL)
        .err()
        .map(|error| (error.line, error.problem))
}

proptest! {
    #[test]
    fn test_parse_feature_property_round_trips_rendered_features(
        generated_feature in feature(),
    ) {
        let parsed_feature = parsed(&render_feature(&generated_feature))?;

        prop_assert_eq!(without_lines(&parsed_feature), generated_feature);
    }

    #[test]
    fn test_parse_feature_property_every_error_names_the_file_label(
        file_label in "requirements/[a-z]{1,10}\\.feature",
        words in WORDS_PATTERN,
    ) {
        let text = format!("Feature: F\n  Rule: R\n  {words}\n");

        let error = parse_feature(&text, &file_label).err();

        let location = error.map(|error| (error.file, error.line));
        prop_assert_eq!(location, Some((file_label, 3)));
    }

    #[test]
    fn test_read_line_property_blank_lines_anywhere_change_nothing(
        generated_feature in feature(),
        blank_lines in vec((any::<Index>(), BLANK_PATTERN), 0..5),
    ) {
        let mut lines = text_lines(&render_feature(&generated_feature));
        for (position, blank_line) in blank_lines {
            let index = position.index(lines.len() + 1);
            lines.insert(index, blank_line);
        }

        let parsed_feature = parsed(&join_lines(&lines))?;

        prop_assert_eq!(without_lines(&parsed_feature), generated_feature);
    }

    #[test]
    fn test_classify_line_property_indentation_changes_nothing(
        generated_feature in feature(),
        indentations in vec(INDENTATION_PATTERN, INDENTATION_COUNT),
    ) {
        let lines = text_lines(&render_feature(&generated_feature));
        let mut indented_lines = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            let indentation = &indentations[index % INDENTATION_COUNT];
            let trimmed = line.trim();
            let indented_line = format!("{indentation}{trimmed}{indentation}");
            indented_lines.push(indented_line);
        }

        let parsed_feature = parsed(&join_lines(&indented_lines))?;

        prop_assert_eq!(without_lines(&parsed_feature), generated_feature);
    }

    #[test]
    fn test_split_table_row_property_spacing_around_cells_changes_nothing(
        cells in vec(CELL_PATTERN, 1..4),
        spacing in BLANK_PATTERN,
    ) {
        let separator = format!("{spacing}|{spacing}");
        let row = format!("|{spacing}{}{spacing}|", cells.join(&separator));
        let text = format!(
            "Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n{row}\n"
        );

        let parsed_feature = parsed(&text)?;

        let table = &parsed_feature.rules[0].scenarios[0].steps[0].table;
        prop_assert_eq!(table, &vec![cells]);
    }

    #[test]
    fn test_split_tags_property_tags_keep_their_order(
        tags in vec(TAG_PATTERN, 1..5),
        spacing in "[ \t]{1,3}",
    ) {
        let tag_line = tags.join(&spacing);
        let text = format!(
            "Feature: F\n  Rule: R\n    {tag_line}\n    Scenario: S\n      \
             Given x\n"
        );

        let parsed_feature = parsed(&text)?;

        prop_assert_eq!(&parsed_feature.rules[0].scenarios[0].tags, &tags);
    }

    #[test]
    fn test_collect_tags_property_tags_on_several_lines_join_in_order(
        tag_lines in vec(vec(TAG_PATTERN, 1..3), 1..4),
    ) {
        let mut lines = vec!["Feature: F".to_owned(), "  Rule: R".to_owned()];
        let mut expected_tags = Vec::new();
        for tag_line in &tag_lines {
            lines.push(format!("    {}", tag_line.join(" ")));
            expected_tags.extend(tag_line.iter().cloned());
        }
        lines.push("    Scenario: S".to_owned());
        lines.push("      Given x".to_owned());

        let parsed_feature = parsed(&join_lines(&lines))?;

        let tags = &parsed_feature.rules[0].scenarios[0].tags;
        prop_assert_eq!(tags, &expected_tags);
    }

    #[test]
    fn test_refuse_dangling_tags_property_tags_before_a_rule_name_their_line(
        generated_feature in feature(),
        rule_choice in any::<Index>(),
        tag in TAG_PATTERN,
    ) {
        let mut lines = text_lines(&render_feature(&generated_feature));
        let rule_positions = positions_starting_with(&lines, "Rule:");
        let chosen_position = rule_choice.index(rule_positions.len());
        let tag_index = rule_positions[chosen_position];
        lines.insert(tag_index, format!("  {tag}"));

        let problem = problem_of(&join_lines(&lines));

        let expected = (tag_index + 1, ParseProblem::TagsWithoutScenario);
        prop_assert_eq!(problem, Some(expected));
    }

    #[test]
    fn test_start_feature_property_a_second_feature_line_is_refused(
        generated_feature in feature(),
        position in any::<Index>(),
        name in NAME_PATTERN,
    ) {
        let mut lines = text_lines(&render_feature(&generated_feature));
        let points = insertion_points_after_the_feature_line(&lines);
        let index = points[position.index(points.len())];
        let feature_line = format!("Feature: {name}");
        lines.insert(index, feature_line.clone());

        let problem = problem_of(&join_lines(&lines));

        let refusal = ParseProblem::UnexpectedLine { text: feature_line };
        prop_assert_eq!(problem, Some((index + 1, refusal)));
    }

    #[test]
    fn test_start_rule_property_rule_names_keep_their_order(
        generated_feature in feature(),
    ) {
        let parsed_feature = parsed(&render_feature(&generated_feature))?;

        let mut parsed_names = Vec::new();
        for rule in &parsed_feature.rules {
            parsed_names.push(rule.name.clone());
        }
        let mut generated_names = Vec::new();
        for rule in &generated_feature.rules {
            generated_names.push(rule.name.clone());
        }
        prop_assert_eq!(parsed_names, generated_names);
    }

    #[test]
    fn test_start_rule_property_a_rule_before_the_feature_is_refused(
        generated_feature in feature(),
        name in NAME_PATTERN,
    ) {
        let rule_line = format!("Rule: {name}");
        let rendered = render_feature(&generated_feature);
        let text = format!("{rule_line}\n{rendered}");

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine { text: rule_line };
        prop_assert_eq!(problem, Some((1, refusal)));
    }

    #[test]
    fn test_start_scenario_property_line_points_at_the_scenario_keyword(
        generated_feature in feature(),
    ) {
        let text = render_feature(&generated_feature);
        let lines = text_lines(&text);

        let parsed_feature = parsed(&text)?;

        for scenario in every_scenario(&parsed_feature) {
            let expected = format!("Scenario: {}", scenario.name);
            prop_assert_eq!(lines[scenario.line - 1].trim(), expected);
        }
    }

    #[test]
    fn test_accept_description_property_description_lines_change_nothing(
        generated_feature in feature(),
        description_lines in vec(DESCRIPTION_PATTERN, 0..4),
    ) {
        let mut lines = text_lines(&render_feature(&generated_feature));
        for description_line in description_lines {
            lines.insert(1, format!("  {description_line}"));
        }

        let parsed_feature = parsed(&join_lines(&lines))?;

        prop_assert_eq!(without_lines(&parsed_feature), generated_feature);
    }

    #[test]
    fn test_unexpected_line_property_names_the_offending_text(
        generated_feature in feature(),
        words in WORDS_PATTERN,
        indentation in INDENTATION_PATTERN,
    ) {
        let rendered = render_feature(&generated_feature);
        let text = format!("{rendered}{indentation}{words}\n");
        let line = text_lines(&text).len();

        let problem = problem_of(&text);

        let refusal = ParseProblem::UnexpectedLine { text: words };
        prop_assert_eq!(problem, Some((line, refusal)));
    }
}
