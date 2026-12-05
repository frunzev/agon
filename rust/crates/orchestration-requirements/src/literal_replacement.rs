use std::collections::BTreeMap;

use crate::feature_model::{Scenario, Step};

pub(crate) type LiteralReplacements = BTreeMap<String, String>;

pub(crate) fn replace_scenario_literals(
    scenario: &Scenario,
    replacements: &LiteralReplacements,
) -> Scenario {
    let mut steps = Vec::new();
    for step in &scenario.steps {
        let mut table = Vec::new();
        for row in &step.table {
            let mut replaced_row = Vec::new();
            for cell in row {
                replaced_row.push(replace_literals(cell, replacements));
            }
            table.push(replaced_row);
        }

        steps.push(Step {
            kind: step.kind,
            text: replace_literals(&step.text, replacements),
            table,
        });
    }

    Scenario {
        steps,
        ..scenario.clone()
    }
}

fn replace_literals(text: &str, replacements: &LiteralReplacements) -> String {
    let mut replaced_text = String::new();
    let mut remaining = text;

    while let Some(next_character) = remaining.chars().next() {
        let literal_at_start =
            longest_literal_at_start(remaining, replacements);
        if let Some((replacement, after_literal)) = literal_at_start {
            replaced_text.push_str(replacement);
            remaining = after_literal;
        } else {
            replaced_text.push(next_character);
            remaining = &remaining[next_character.len_utf8()..];
        }
    }

    replaced_text
}

fn longest_literal_at_start<'text, 'map>(
    text: &'text str,
    replacements: &'map LiteralReplacements,
) -> Option<(&'map str, &'text str)> {
    let mut longest: Option<(&str, &str)> = None;
    for (literal, replacement) in replacements {
        let Some(after_literal) = text.strip_prefix(literal.as_str()) else {
            continue;
        };
        let is_longer = longest.is_none_or(|(_, after_longest)| {
            after_literal.len() < after_longest.len()
        });
        if is_longer {
            longest = Some((replacement, after_literal));
        }
    }
    longest
}
