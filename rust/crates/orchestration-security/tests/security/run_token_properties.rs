use std::collections::HashSet;

use orchestration_security::run_tokens::{
    digest_run_token, generate_run_token,
};
use proptest::prelude::*;

const TOKEN_LENGTH: usize = 64;
const DIGEST_LENGTH: usize = 64;

fn is_lowercase_hexadecimal(text: &str) -> bool {
    text.chars()
        .all(|character| matches!(character, '0'..='9' | 'a'..='f'))
}

proptest! {
    #[test]
    fn test_generate_run_token_property_tokens_are_long_and_never_repeat(
        token_count in 1_usize..50,
    ) {
        let mut run_tokens = HashSet::new();
        for _ in 0..token_count {
            let run_token = generate_run_token()
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            prop_assert_eq!(run_token.len(), TOKEN_LENGTH);
            prop_assert!(is_lowercase_hexadecimal(&run_token));
            run_tokens.insert(run_token);
        }

        prop_assert_eq!(run_tokens.len(), token_count);
    }

    #[test]
    fn test_digest_run_token_property_is_stable_and_hides_the_token(
        run_token in "[0-9a-f]{64}",
    ) {
        let digest = digest_run_token(&run_token);

        prop_assert_eq!(digest.len(), DIGEST_LENGTH);
        prop_assert!(is_lowercase_hexadecimal(&digest));
        prop_assert_ne!(&digest, &run_token);
        prop_assert_eq!(digest_run_token(&run_token), digest);
    }

    #[test]
    fn test_digest_run_token_property_other_tokens_have_other_digests(
        run_token in any::<String>(),
        other_run_token in any::<String>(),
    ) {
        prop_assume!(run_token != other_run_token);

        let digest = digest_run_token(&run_token);

        prop_assert_ne!(digest, digest_run_token(&other_run_token));
    }
}
