use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::edit_rules::device::rule_title_properties::rule_workspace::{
    TITLE_CASES, create_rule, list_rule_titles, prepared_or_panic, update_rule,
};
use crate::edit_rules::server::rule_title_properties::rule_title_strategies::{
    RULE_WORD, blank_title, worded_title,
};
use crate::support::command_builders::PreparedWorkspace;
use crate::support::property_failure::fail;

const KEPT_TITLE: &str = "Keep commits small";
const MOST_UPDATES: usize = 4;

type ReplacementOutcome = Result<(), TestCaseError>;

fn check_on_kept_rule<Titles, Check>(titles: &Titles, check: Check)
where
    Titles: Strategy,
    Check: Fn(&PreparedWorkspace, &Value, Titles::Value) -> ReplacementOutcome,
{
    let prepared = prepared_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(TITLE_CASES));
    let Ok(created) = create_rule(&prepared, KEPT_TITLE) else {
        panic!("the rule is created");
    };
    let rule_id = &created["id"];

    let outcome = runner.run(titles, |title| check(&prepared, rule_id, title));

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_replace_rule_property_refuses_blank_titles() {
    check_on_kept_rule(&blank_title(), |prepared, rule_id, title| {
        let refusal = update_rule(prepared, rule_id, &title);
        let titles = list_rule_titles(prepared).map_err(fail)?;

        let message = refusal.err().unwrap_or_default();
        prop_assert!(message.contains(RULE_WORD), "{}", message);
        prop_assert_eq!(titles, vec![json!(KEPT_TITLE)]);
        Ok(())
    });
}

#[test]
fn test_replace_rule_property_keeps_worded_titles_exactly() {
    check_on_kept_rule(&worded_title(), |prepared, rule_id, title| {
        let updated = update_rule(prepared, rule_id, &title).map_err(fail)?;
        let titles = list_rule_titles(prepared).map_err(fail)?;

        prop_assert_eq!(&updated["title"], &json!(title));
        prop_assert_eq!(titles, vec![json!(title)]);
        Ok(())
    });
}

#[test]
fn test_replace_rule_property_keeps_the_last_worded_title() {
    let titles_strategy =
        vec(prop_oneof![blank_title(), worded_title()], 1..=MOST_UPDATES);

    check_on_kept_rule(&titles_strategy, |prepared, rule_id, titles| {
        let starting_titles = list_rule_titles(prepared).map_err(fail)?;
        let mut expected_title = starting_titles[0].clone();
        for title in &titles {
            let updated = update_rule(prepared, rule_id, title);
            if updated.is_ok() {
                expected_title = json!(title);
            }
            prop_assert_eq!(updated.is_ok(), !title.trim().is_empty());
        }
        let stored_titles = list_rule_titles(prepared).map_err(fail)?;

        prop_assert_eq!(stored_titles, vec![expected_title]);
        Ok(())
    });
}
