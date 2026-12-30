use agon_modules::agents::{Skill, SkillSource, SkillUsage};
use axum::http::StatusCode;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::library_fixtures::{
    CHANGED_DETAILS, DELETED_THEN_MISSING, MOST_ITEMS, delete_twice,
    list_skills, sample_skill, save_skill, save_then_update_skill, skill_path,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_update_skill_property_replaces_fields_but_keeps_the_source(
        name in "[a-z][a-z0-9-]{0,20}",
        summary in "[A-Za-z][A-Za-z ]{0,30}",
        is_automatic in any::<bool>(),
    ) {
        let test = TestServer::start();
        let original = sample_skill("ios-release");
        let usage = if is_automatic {
            SkillUsage::Automatic
        } else {
            SkillUsage::WhenChosen
        };
        let changed = Skill {
            name: name.clone(),
            summary: summary.clone(),
            instructions: CHANGED_DETAILS.to_owned(),
            usage,
            source: SkillSource::BuiltIn,
            ..original.clone()
        };
        let (status, stored) =
            block_on(save_then_update_skill(&test, &original, changed));

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert_eq!(stored.len(), 1);
        prop_assert_eq!(stored[0].id, original.id);
        prop_assert_eq!(stored[0].source, SkillSource::Created);
        prop_assert_eq!(&stored[0].name, &name);
        prop_assert_eq!(&stored[0].summary, &summary);
        prop_assert_eq!(&stored[0].instructions, CHANGED_DETAILS);
        prop_assert_eq!(stored[0].usage, usage);
    }

    #[test]
    fn test_update_skill_property_rejects_invalid_names(
        name in "[a-z]{0,3}[A-Z_ ][a-z]{0,3}",
    ) {
        let test = TestServer::start();
        let original = sample_skill("ios-release");
        let changed = Skill {
            name,
            ..original.clone()
        };
        let (status, stored) =
            block_on(save_then_update_skill(&test, &original, changed));

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(stored, vec![original]);
    }

    #[test]
    fn test_delete_skill_property_removes_only_that_skill(
        count in 1..MOST_ITEMS,
        position in any::<Index>(),
    ) {
        let test = TestServer::start();
        let skills: Vec<Skill> = (0..count)
            .map(|number| sample_skill(&format!("skill-{number}")))
            .collect();
        let deleted = skills[position.index(count)].clone();
        let (statuses, stored) = block_on(async {
            let account = create_account(&test).await;
            for skill in &skills {
                save_skill(&test, &account, skill).await;
            }
            let path = skill_path(deleted.id);
            let statuses = delete_twice(&test, &account, &path).await;
            (statuses, list_skills(&test, &account).await)
        });

        prop_assert_eq!(statuses, DELETED_THEN_MISSING);
        prop_assert_eq!(stored.len(), count - 1);
        prop_assert!(stored.iter().all(|skill| skill.id != deleted.id));
    }
}
