use agon_modules::agents::SkillImprovement;
use proptest::prelude::*;

use crate::server::approval_and_retry_properties::skill_proposal_desk::{
    SUMMARY_PATTERN, ask_for_approval, list_every_approval,
    proposed_instructions, skill_proposal_request,
};
use crate::support::server_properties::skill_improvement_fixtures::{
    start_with_skill, stored_skill,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const PROPOSAL_CASES: u32 = 6;

fn any_improvement() -> impl Strategy<Value = SkillImprovement> {
    prop_oneof![
        Just(SkillImprovement::Never),
        Just(SkillImprovement::AskMe),
        Just(SkillImprovement::Auto),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPOSAL_CASES))]

    #[test]
    fn test_create_approval_property_a_refused_proposal_changes_nothing(
        improvement in any_improvement(),
        summary in SUMMARY_PATTERN,
        instructions in proposed_instructions(),
    ) {
        let test = TestServer::start();

        let (listed, skill_before, skill_after) = block_on(async {
            let improvable = start_with_skill(&test, improvement).await;
            let skill_before = stored_skill(&test, &improvable).await;
            let request =
                skill_proposal_request(&improvable, &summary, &instructions);
            ask_for_approval(&test, &improvable, &request).await;
            let listed = list_every_approval(&test, &improvable).await;
            let skill_after = stored_skill(&test, &improvable).await;
            (listed, skill_before, skill_after)
        });

        prop_assert_eq!(listed, (Vec::new(), Vec::new()));
        prop_assert_eq!(skill_after, skill_before);
    }
}
