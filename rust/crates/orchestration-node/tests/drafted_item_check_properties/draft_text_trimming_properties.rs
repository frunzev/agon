use orchestration_node::item_drafting::RuleDraft;
use proptest::prelude::*;

use crate::drafted_item_check_properties::drafted_item_checks::{
    CHECK_CASES, blank_text_strategy, check_rule, check_work,
    kept_text_strategy, work_wrapper_strategy,
};
use crate::support::drafting_samples::{
    context_strategy, valid_rule_draft, valid_work_draft,
};

const RULE_WORDS: &str = "words";

fn surrounded_text_strategy() -> impl Strategy<Value = (String, String)> {
    (
        blank_text_strategy(),
        kept_text_strategy(),
        blank_text_strategy(),
    )
        .prop_map(|(before, kept, after)| {
            (format!("{before}{kept}{after}"), kept)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHECK_CASES))]

    #[test]
    fn test_trim_draft_text_property_trims_work_and_rule_text_alike(
        context in context_strategy(),
        wrap in work_wrapper_strategy(),
        (surrounded_title, title) in surrounded_text_strategy(),
        (surrounded_details, details) in surrounded_text_strategy(),
    ) {
        let work =
            valid_work_draft(&context, &surrounded_title, &surrounded_details);
        let rule = RuleDraft {
            title: surrounded_title,
            details: surrounded_details,
            ..valid_rule_draft(&context, RULE_WORDS)
        };

        let (checked_work, _) = check_work(&context, &work, wrap)?;
        let (checked_rule, _) = check_rule(&context, &rule)?;

        prop_assert_eq!(&checked_work.title, &title);
        prop_assert_eq!(&checked_work.details, &details);
        prop_assert_eq!(checked_rule.title, title);
        prop_assert_eq!(checked_rule.details, details);
    }
}
