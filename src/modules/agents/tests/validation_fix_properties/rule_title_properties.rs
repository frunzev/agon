use agon_modules::agents::{RuleTitleProblem, validate_rule_title};
use proptest::prelude::*;

use crate::rule_samples::everywhere_rule::{
    render_lone_rule, rule_everywhere,
};
use crate::rule_samples::white_space_runs::white_space_run;

const RULE_WORD: &str = "rule";

fn visible_character() -> impl Strategy<Value = char> {
    any::<char>().prop_filter("a visible character", |character| {
        !character.is_whitespace()
    })
}

fn any_title() -> impl Strategy<Value = String> {
    prop_oneof![
        white_space_run(),
        (white_space_run(), visible_character(), white_space_run()).prop_map(
            |(before, character, after)| format!("{before}{character}{after}")
        ),
        any::<String>(),
    ]
}

fn render_title_line(title: &str) -> String {
    let rule = rule_everywhere(title.to_owned(), String::new());
    let markdown = render_lone_rule(rule);
    let title_line = markdown.lines().find(|line| line.starts_with('-'));
    title_line.unwrap_or_default().to_owned()
}

proptest! {
    #[test]
    fn test_validate_rule_title_property_refuses_every_blank_title(
        title in white_space_run(),
    ) {
        let verdict = validate_rule_title(&title);

        prop_assert_eq!(&verdict, &Err(RuleTitleProblem::Blank));
        let message = verdict.err().map(|problem| problem.to_string());
        prop_assert!(message.unwrap_or_default().contains(RULE_WORD));
    }

    #[test]
    fn test_validate_rule_title_property_accepts_any_visible_character(
        before in white_space_run(),
        character in visible_character(),
        after in white_space_run(),
    ) {
        let title = format!("{before}{character}{after}");

        prop_assert_eq!(validate_rule_title(&title), Ok(()));
    }

    #[test]
    fn test_validate_rule_title_property_accepted_titles_render_a_word(
        title in any_title(),
    ) {
        let first_word = title.split_whitespace().next();
        let title_line = render_title_line(&title);

        match validate_rule_title(&title) {
            Ok(()) => {
                let word = first_word.unwrap_or_default();
                prop_assert!(!word.is_empty());
                let starts_with_word =
                    title_line.starts_with(&format!("- {word}"));
                prop_assert!(starts_with_word, "{}", title_line);
            }
            Err(RuleTitleProblem::Blank) => {
                prop_assert_eq!(first_word, None);
            }
        }
    }
}
