use proptest::prelude::*;

use crate::scenario_variation::{
    ONE_TITLE, distinct_values, run_varied_steps, vary_named_scenario,
};
use crate::task_window_steps::{
    list_task_window_steps, load_task_window_feature,
};

const PROPERTY_CASES: u32 = 1;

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
}
