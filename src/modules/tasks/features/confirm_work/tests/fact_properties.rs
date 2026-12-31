use std::collections::BTreeMap;

use agon_modules::tasks::describe_facts;
use agon_modules::workflows::is_hidden_character;
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use serde_json::{Map, Value, json};

const FIELD_PATTERN: &str = "[a-z][a-z_]{0,8}";
const TEXT_PATTERN: &str = "\\PC{0,24}";
const DEEPEST: u32 = 3;
const MOST_NODES: u32 = 24;
const MOST_FIELDS: u32 = 4;

fn any_content() -> impl Strategy<Value = Value> {
    let single = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i32>().prop_map(|number| json!(number)),
        TEXT_PATTERN.prop_map(Value::String),
    ];
    single.prop_recursive(DEEPEST, MOST_NODES, MOST_FIELDS, |inner| {
        prop_oneof![
            vec(inner.clone(), 0..=MOST_FIELDS as usize)
                .prop_map(Value::Array),
            btree_map(FIELD_PATTERN, inner, 1..=MOST_FIELDS as usize)
                .prop_map(|fields| {
                    Value::Object(fields.into_iter().collect::<Map<_, _>>())
                }),
        ]
    })
}

fn list_singles(content: &Value) -> Vec<&Value> {
    match content {
        Value::Object(fields) => {
            fields.values().flat_map(list_singles).collect()
        }
        Value::Array(values) if !values.is_empty() => {
            values.iter().flat_map(list_singles).collect()
        }
        single => vec![single],
    }
}

proptest! {
    #[test]
    fn test_describe_facts_property_shows_every_part_in_order(
        content in any_content(),
    ) {
        let facts = describe_facts(&content, &BTreeMap::new());

        let singles = list_singles(&content);
        prop_assert_eq!(facts.len(), singles.len());
        for (fact, single) in facts.iter().zip(singles) {
            if let Value::String(text) = single {
                let has_hidden = text.chars().any(is_hidden_character);
                prop_assert_eq!(&fact.text == text, !has_hidden);
            } else {
                prop_assert!(!fact.text.is_empty());
            }
        }
    }

    #[test]
    fn test_describe_facts_property_different_values_look_different(
        first in any_content(),
        second in any_content(),
        field in FIELD_PATTERN,
    ) {
        let shown = [&first, &second].map(|content| {
            describe_facts(&json!({ &field: content }), &BTreeMap::new())
        });
        let texts = [&first, &second].map(|content| {
            list_singles(content)
                .into_iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        });

        prop_assert!(texts[0] == texts[1] || shown[0] != shown[1]);
    }

    #[test]
    fn test_describe_facts_property_nothing_hides_in_a_text(
        text in any::<String>(),
        field in FIELD_PATTERN,
    ) {
        let facts =
            describe_facts(&json!({ &field: text }), &BTreeMap::new());

        let shown = facts[0].text.replace('\n', "");
        prop_assert!(!shown.chars().any(is_hidden_character));
        for character in text.chars() {
            let is_shown = facts[0].text.contains(character);
            prop_assert!(is_shown || is_hidden_character(character));
        }
    }

    #[test]
    fn test_describe_facts_property_an_id_is_shown_by_its_name(
        name in "[A-Za-z ]{1,24}",
        identifier in "[0-9a-f]{12}",
        field in FIELD_PATTERN,
    ) {
        let names = BTreeMap::from([(identifier.clone(), name.clone())]);

        let facts = describe_facts(&json!({ &field: identifier }), &names);

        prop_assert_eq!(facts.len(), 1);
        prop_assert_eq!(&facts[0].text, &name);
    }
}
