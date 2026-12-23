use orchestration_core::secret_hiding::hide_secrets;
use proptest::prelude::*;

const GITHUB_TOKEN_PATTERN: &str =
    "gh[pousr]_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9]{22}_[A-Za-z0-9]{59}";
const CLAUDE_KEY_PATTERN: &str = "sk-ant-api03-[A-Za-z0-9_-]{24,95}";
const PLAIN_TEXT_PATTERN: &str = "[ a-f.,:/\"\u{e9}\u{4e2d}]{0,30}";
const PLAIN_ENDING_PATTERN: &str = "([ .,:/\"\u{e9}][ a-f.,:/\"]{0,30})?";
const SHORT_SECRET_PATTERN: &str = "(ghp_|github_pat_|sk-ant-)[a-z0-9]{0,19}";
const HIDDEN_MARK: char = '•';

fn any_secret() -> impl Strategy<Value = String> {
    prop_oneof![GITHUB_TOKEN_PATTERN, CLAUDE_KEY_PATTERN]
}

proptest! {
    #[test]
    fn test_hide_secrets_property_only_the_secret_is_hidden(
        before in PLAIN_TEXT_PATTERN,
        secret in any_secret(),
        after in PLAIN_ENDING_PATTERN,
    ) {
        let shown = hide_secrets(&format!("{before}{secret}{after}"));

        prop_assert!(!shown.contains(&secret));
        prop_assert!(shown.contains(HIDDEN_MARK));
        prop_assert!(shown.starts_with(&before));
        prop_assert!(shown.ends_with(&after));
    }

    #[test]
    fn test_hide_secrets_property_every_secret_of_a_text_is_hidden(
        secrets in proptest::collection::vec(any_secret(), 1..5),
    ) {
        let shown = hide_secrets(&secrets.join(" "));

        for secret in &secrets {
            prop_assert!(!shown.contains(secret));
        }
        prop_assert_eq!(shown.split(' ').count(), secrets.len());
    }

    #[test]
    fn test_hide_secrets_property_text_without_secrets_stays(
        text in PLAIN_TEXT_PATTERN,
        short_secret in SHORT_SECRET_PATTERN,
    ) {
        let written = format!("{text} {short_secret}");

        prop_assert_eq!(hide_secrets(&written), written);
    }

    #[test]
    fn test_hide_secrets_property_hiding_twice_changes_nothing(
        text in "\\PC{0,60}",
        secret in any_secret(),
    ) {
        let shown = hide_secrets(&format!("{text}{secret}"));

        prop_assert_eq!(hide_secrets(&shown), shown);
    }

    #[test]
    fn test_hide_secrets_property_json_stays_readable(
        text in "\\PC{0,40}",
        secret in any_secret(),
    ) {
        let written = serde_json::json!({ "text": format!("{text}\n{secret}") });

        let shown = hide_secrets(&written.to_string());

        let is_json =
            serde_json::from_str::<serde_json::Value>(&shown).is_ok();
        prop_assert!(is_json, "{shown}");
    }
}
