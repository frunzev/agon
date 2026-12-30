use agon_modules::agents::Rule;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::edit_rules::server::rule_title_properties::rule_title_strategies::{
    RULE_WORD, blank_title, worded_title,
};
use crate::support::server_properties::library_fixtures::{
    sample_rule, save_then_update_rule,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const KEPT_TITLE: &str = "Keep commits small";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_update_rule_property_refuses_blank_titles(
        title in blank_title(),
    ) {
        let test = TestServer::start();
        let kept_rule = sample_rule(KEPT_TITLE, true);
        let blank_rule = Rule {
            title,
            ..kept_rule.clone()
        };
        let (response, stored) =
            block_on(save_then_update_rule(&test, &kept_rule, blank_rule));

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        let message = response.error_message();
        prop_assert!(message.contains(RULE_WORD), "{}", message);
        prop_assert_eq!(stored, vec![kept_rule]);
    }

    #[test]
    fn test_update_rule_property_keeps_worded_titles_exactly(
        title in worded_title(),
    ) {
        let test = TestServer::start();
        let original_rule = sample_rule(KEPT_TITLE, true);
        let worded_rule = Rule {
            title: title.clone(),
            ..original_rule.clone()
        };
        let (response, stored) = block_on(save_then_update_rule(
            &test,
            &original_rule,
            worded_rule,
        ));

        prop_assert_eq!(response.status, StatusCode::OK);
        prop_assert_eq!(stored.len(), 1);
        prop_assert_eq!(&stored[0].title, &title);
    }
}
