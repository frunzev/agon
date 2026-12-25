use proptest::prelude::*;

use crate::scenario_variation::{
    ONE_TITLE, TITLE_PATTERN, distinct_values, run_varied_steps,
    vary_named_scenario,
};
use crate::task_window_steps::{
    list_task_window_steps, load_task_window_feature,
};

const PROPERTY_CASES: u32 = 1;
const MESSAGE_PATTERN: &str = "[a-z]{4,9} [a-z]{4,9} [a-z]{4,9}";
const WORD_PATTERN: &str = "[A-Z][a-z]{5,9}";
const TITLE_AND_MESSAGE: &[&str] = &[TITLE_PATTERN, MESSAGE_PATTERN];
const TITLE_AND_TWO_MESSAGES: &[&str] =
    &[TITLE_PATTERN, MESSAGE_PATTERN, MESSAGE_PATTERN];
const TITLE_AND_TWO_ANSWERS: &[&str] =
    &[TITLE_PATTERN, WORD_PATTERN, WORD_PATTERN];

fn run_varied_scenario(
    scenario_name: &str,
    literals: &[&str],
    replacements: &[String],
) -> Result<(), String> {
    let feature = load_task_window_feature()?;
    let varied =
        vary_named_scenario(feature, scenario_name, literals, replacements)?;
    run_varied_steps(&varied, &list_task_window_steps())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]
    #[test]
    fn test_check_message_received_property_keeps_the_agent_working(
        replacements in distinct_values(TITLE_AND_MESSAGE),
    ) {
        let outcome = run_varied_scenario(
            "A message sent while the agent works reaches the agent",
            &["Fix login", "also check the logout flow"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_write_two_messages_property_keeps_their_order(
        replacements in distinct_values(TITLE_AND_TWO_MESSAGES),
    ) {
        let outcome = run_varied_scenario(
            "Messages reach the agent in the order they were sent",
            &["Fix login", "first", "second"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_write_message_property_reaches_a_later_start(
        replacements in distinct_values(TITLE_AND_MESSAGE),
    ) {
        let outcome = run_varied_scenario(
            "A message sent before the agent starts reaches the agent",
            &["Fix login", "also check the logout flow"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_pick_answer_property_reaches_the_agent(
        replacements in distinct_values(TITLE_AND_TWO_ANSWERS),
    ) {
        let outcome = run_varied_scenario(
            "The agent goes on with the answer the user picks",
            &["Fix login", "OAuth", "Passwords"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_change_line_property_shows_the_diff_live(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A change shows while the agent is still working",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_own_command_ran_property_reaches_claude_code(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A slash command runs as that agent's own command \
             (Claude Code, /compact)",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_own_command_ran_property_reaches_codex(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A slash command runs as that agent's own command (Codex, /diff)",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_own_command_ran_property_reaches_gemini(
        replacements in distinct_values(ONE_TITLE),
    ) {
        let outcome = run_varied_scenario(
            "A slash command runs as that agent's own command \
             (Gemini CLI, /stats)",
            &["Fix login"],
            &replacements,
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_check_answer_refers_to_property_repeats_the_message(
        title in TITLE_PATTERN,
        word in WORD_PATTERN,
    ) {
        let message = format!("use {word} instead of passwords");
        let outcome = run_varied_scenario(
            "The agent acts on the message",
            &["Fix login", "use OAuth instead of passwords", "OAuth"],
            &[title, message, word],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_start_editing_property_shows_the_file_live(
        title in TITLE_PATTERN,
        file_name in "[a-z]{4,9}",
    ) {
        let path = format!("src/{file_name}.rs");
        let sentence = format!("Editing {path}");
        let outcome = run_varied_scenario(
            "New agent activity appears without a refresh",
            &["Fix login", "src/login.rs", "Editing src/login.rs"],
            &[title, path, sentence],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
