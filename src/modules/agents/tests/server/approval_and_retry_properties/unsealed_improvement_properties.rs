use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::approval_and_retry_properties::skill_proposal_desk::{
    PLAIN_INSTRUCTIONS_PATTERN, UNSEALED_REFUSAL, asking_or_automatic,
    propose_instructions,
};
use crate::support::server_properties::skill_improvement_fixtures::start_with_skill;
use crate::support::server_properties::test_client::{TestServer, block_on};

const IMPROVEMENT_CASES: u32 = 6;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(IMPROVEMENT_CASES))]

    #[test]
    fn test_take_improvement_property_plain_instructions_are_refused(
        improvement in asking_or_automatic(),
        instructions in PLAIN_INSTRUCTIONS_PATTERN,
    ) {
        let test = TestServer::start();

        let response = block_on(async {
            let improvable = start_with_skill(&test, improvement).await;
            propose_instructions(&test, &improvable, &instructions).await
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(response.error_message(), UNSEALED_REFUSAL);
    }
}
