use std::collections::BTreeMap;

use orchestration_requirements::feature_model::{Scenario, Step, StepKind};
use orchestration_requirements::literal_variation::{
    EmptyLiteral, vary_scenario_literals,
};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::feature_strategies::scenario;

const LITERAL_PATTERN: &str = "[A-Z]{2,6}";
const REPLACEMENT_PATTERN: &str = "[a-z0-9 ]{0,8}";
const FILLER_PATTERN: &str = "[a-z]{1,6}";
const LARGEST_LITERAL_COUNT: usize = 4;
const LARGEST_PIECE_COUNT: usize = 6;

#[derive(Clone, Debug)]
enum TextPiece {
    Filler(String),
    Literal(Index),
}

fn text_piece() -> impl Strategy<Value = TextPiece> {
    prop_oneof![
        FILLER_PATTERN.prop_map(TextPiece::Filler),
        any::<Index>().prop_map(TextPiece::Literal),
    ]
}

fn fill_text(pieces: &[TextPiece], values: &[String]) -> String {
    let mut filled_pieces = Vec::new();
    for piece in pieces {
        match piece {
            TextPiece::Filler(filler) => filled_pieces.push(filler.clone()),
            TextPiece::Literal(index) => {
                let value = values[index.index(values.len())].clone();
                filled_pieces.push(value);
            }
        }
    }
    filled_pieces.join(" ")
}

fn one_step_scenario(text: &str, cell: &str) -> Scenario {
    Scenario {
        name: "S".to_owned(),
        tags: vec!["@server".to_owned()],
        steps: vec![Step {
            kind: StepKind::When,
            text: text.to_owned(),
            table: vec![vec![cell.to_owned()]],
        }],
        line: 9,
    }
}

fn replacements_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut replacements = BTreeMap::new();
    for (literal, replacement) in pairs {
        replacements.insert((*literal).to_owned(), (*replacement).to_owned());
    }
    replacements
}

#[test]
fn every_occurrence_is_replaced() -> Result<(), EmptyLiteral> {
    let original = one_step_scenario("office-pc and office-pc", "office-pc");
    let replacements = replacements_of(&[("office-pc", "lab")]);

    let varied = vary_scenario_literals(&original, &replacements)?;

    assert_eq!(varied, one_step_scenario("lab and lab", "lab"));
    Ok(())
}

#[test]
fn replacements_happen_at_the_same_time() -> Result<(), EmptyLiteral> {
    let original = one_step_scenario("a then b", "b a");
    let replacements = replacements_of(&[("a", "b"), ("b", "a")]);

    let varied = vary_scenario_literals(&original, &replacements)?;

    assert_eq!(varied, one_step_scenario("b then a", "a b"));
    Ok(())
}

#[test]
fn the_longest_literal_wins() -> Result<(), EmptyLiteral> {
    let original = one_step_scenario("office-pc", "office");
    let replacements = replacements_of(&[("office", "X"), ("office-pc", "Y")]);

    let varied = vary_scenario_literals(&original, &replacements)?;

    assert_eq!(varied, one_step_scenario("Y", "X"));
    Ok(())
}

#[test]
fn an_empty_literal_is_refused() {
    let original = one_step_scenario("x", "y");
    let replacements = replacements_of(&[("", "z")]);

    let varied = vary_scenario_literals(&original, &replacements);

    assert_eq!(varied, Err(EmptyLiteral));
}

proptest! {
    #[test]
    fn test_vary_scenario_literals_property_replaces_every_occurrence(
        literal_pairs in btree_map(
            LITERAL_PATTERN,
            REPLACEMENT_PATTERN,
            1..=LARGEST_LITERAL_COUNT,
        ),
        text_template in vec(text_piece(), 1..=LARGEST_PIECE_COUNT),
        cell_template in vec(text_piece(), 1..=LARGEST_PIECE_COUNT),
    ) {
        let literals: Vec<String> = literal_pairs.keys().cloned().collect();
        let values: Vec<String> = literal_pairs.values().cloned().collect();
        let original = one_step_scenario(
            &fill_text(&text_template, &literals),
            &fill_text(&cell_template, &literals),
        );

        let varied = vary_scenario_literals(&original, &literal_pairs);

        let expected = one_step_scenario(
            &fill_text(&text_template, &values),
            &fill_text(&cell_template, &values),
        );
        prop_assert_eq!(varied, Ok(expected));
    }

    #[test]
    fn test_vary_scenario_literals_property_other_text_is_unchanged(
        original in scenario(),
        literal_pairs in btree_map(
            LITERAL_PATTERN,
            REPLACEMENT_PATTERN,
            0..=LARGEST_LITERAL_COUNT,
        ),
    ) {
        let varied = vary_scenario_literals(&original, &literal_pairs);

        prop_assert_eq!(varied, Ok(original));
    }

    #[test]
    fn test_vary_scenario_literals_property_refuses_an_empty_literal(
        original in scenario(),
        replacement in REPLACEMENT_PATTERN,
    ) {
        let replacements = replacements_of(&[("", &replacement)]);

        let varied = vary_scenario_literals(&original, &replacements);

        prop_assert_eq!(varied, Err(EmptyLiteral));
    }

    #[test]
    fn test_replace_literals_property_a_swap_twice_gives_the_original(
        first in LITERAL_PATTERN,
        second in LITERAL_PATTERN,
        text_template in vec(text_piece(), 1..=LARGEST_PIECE_COUNT),
    ) {
        prop_assume!(!first.contains(&second) && !second.contains(&first));
        let literals = vec![first.clone(), second.clone()];
        let original = one_step_scenario(
            &fill_text(&text_template, &literals),
            &fill_text(&text_template, &literals),
        );
        let swap = replacements_of(&[(&first, &second), (&second, &first)]);

        let swapped = vary_scenario_literals(&original, &swap);
        let swapped_back = swapped
            .and_then(|swapped| vary_scenario_literals(&swapped, &swap));

        prop_assert_eq!(swapped_back, Ok(original));
    }

    #[test]
    fn test_longest_literal_at_start_property_the_longest_literal_wins(
        shorter in LITERAL_PATTERN,
        rest in LITERAL_PATTERN,
        shorter_replacement in REPLACEMENT_PATTERN,
        longer_replacement in REPLACEMENT_PATTERN,
    ) {
        let longer = format!("{shorter}{rest}");
        let original = one_step_scenario(&longer, &shorter);
        let replacements = replacements_of(&[
            (&shorter, &shorter_replacement),
            (&longer, &longer_replacement),
        ]);

        let varied = vary_scenario_literals(&original, &replacements);

        let expected =
            one_step_scenario(&longer_replacement, &shorter_replacement);
        prop_assert_eq!(varied, Ok(expected));
    }

    #[test]
    fn test_replace_scenario_literals_property_keeps_everything_else(
        original in scenario(),
        literal in "[a-z]",
        replacement in "[A-Z]{1,3}",
    ) {
        let replacements = replacements_of(&[(&literal, &replacement)]);

        let varied = vary_scenario_literals(&original, &replacements)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;

        prop_assert_eq!(&varied.name, &original.name);
        prop_assert_eq!(&varied.tags, &original.tags);
        prop_assert_eq!(varied.line, original.line);
        prop_assert_eq!(varied.steps.len(), original.steps.len());
        for (varied_step, step) in varied.steps.iter().zip(&original.steps) {
            prop_assert_eq!(varied_step.kind, step.kind);
            let expected_text = step.text.replace(&literal, &replacement);
            prop_assert_eq!(&varied_step.text, &expected_text);
            let rows = varied_step.table.iter().zip(&step.table);
            for (varied_row, row) in rows {
                for (varied_cell, cell) in varied_row.iter().zip(row) {
                    let expected_cell = cell.replace(&literal, &replacement);
                    prop_assert_eq!(varied_cell, &expected_cell);
                }
            }
        }
    }
}
