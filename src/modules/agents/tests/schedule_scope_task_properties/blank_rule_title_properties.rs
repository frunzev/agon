use agon_modules::agents::{Rule, render_agents_markdown};
use agon_shared::ids::{ProjectId, WorkspaceId};
use agon_shared::scope::applies_to;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::rule_samples::everywhere_rule::rule_everywhere;
use crate::rule_samples::white_space_runs::white_space_run;
use crate::support::business_rules::entity_strategies::rule_with_text;
use crate::support::scope::scope_strategies::{
    project_identifier, workspace_identifier,
};

const MOST_RULES: usize = 6;
const ITEM_PREFIX: &str = "- ";
const EMPTY_ITEM_LINE: &str = "- .";

fn written_title() -> impl Strategy<Value = String> {
    "[A-Za-z][a-z]{0,6}( [a-z]{1,5}){0,2}[.!?]?"
}

fn any_details() -> impl Strategy<Value = String> {
    "[ a-z\n]{0,20}"
}

fn blank_or_written_rule() -> impl Strategy<Value = Rule> {
    let title = prop_oneof![white_space_run(), written_title()];
    rule_with_text(title, any_details())
}

fn has_blank_title(rule: &Rule) -> bool {
    rule.title.trim().is_empty()
}

proptest! {
    #[test]
    fn test_render_agents_markdown_property_skips_rules_with_blank_titles(
        rules in vec(blank_or_written_rule(), 0..MOST_RULES),
        workspace_id in workspace_identifier(),
        project_id in project_identifier(),
    ) {
        let mut titled_rules: Vec<Rule> = Vec::new();
        for rule in &rules {
            if !has_blank_title(rule) {
                titled_rules.push(rule.clone());
            }
        }

        let with_blank_rules =
            render_agents_markdown(&rules, workspace_id, project_id);
        let without_blank_rules =
            render_agents_markdown(&titled_rules, workspace_id, project_id);

        prop_assert_eq!(with_blank_rules, without_blank_rules);
    }

    #[test]
    fn test_render_agents_markdown_property_only_blank_titles_give_no_file(
        titles in vec(white_space_run(), 1..MOST_RULES),
        details in vec(any_details(), MOST_RULES),
    ) {
        let mut rules: Vec<Rule> = Vec::new();
        for (title, detail) in titles.into_iter().zip(details) {
            rules.push(rule_everywhere(title, detail));
        }
        let workspace_id = WorkspaceId(Uuid::nil());
        let project_id = ProjectId(Uuid::nil());

        let markdown =
            render_agents_markdown(&rules, workspace_id, project_id);

        prop_assert_eq!(markdown, "");
    }

    #[test]
    fn test_render_agents_markdown_property_every_item_names_its_rule(
        rules in vec(blank_or_written_rule(), 0..MOST_RULES),
        workspace_id in workspace_identifier(),
        project_id in project_identifier(),
    ) {
        let mut expected_item_count = 0;
        for rule in &rules {
            let applies = applies_to(&rule.scope, workspace_id, project_id);
            if rule.enabled && applies && !has_blank_title(rule) {
                expected_item_count += 1;
            }
        }

        let markdown =
            render_agents_markdown(&rules, workspace_id, project_id);

        let mut item_count = 0;
        for line in markdown.lines() {
            prop_assert_ne!(line, EMPTY_ITEM_LINE);
            if let Some(item_text) = line.strip_prefix(ITEM_PREFIX) {
                let first_character = item_text.chars().next();
                let is_visible = first_character
                    .is_some_and(|character| !character.is_whitespace());
                prop_assert!(is_visible, "{}", line);
                item_count += 1;
            }
        }
        prop_assert_eq!(item_count, expected_item_count);
    }
}
