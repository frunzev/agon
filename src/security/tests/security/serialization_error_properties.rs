use orchestration_security::error::SecurityError;
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_from_property_a_json_problem_never_leaks_its_text(
        broken_json in "\\{[a-z]{1,20}",
    ) {
        let parsed = serde_json::from_str::<serde_json::Value>(&broken_json);
        let problem = parsed.map_err(SecurityError::from);

        prop_assert_eq!(problem, Err(SecurityError::SerializationFailed));
    }
}
