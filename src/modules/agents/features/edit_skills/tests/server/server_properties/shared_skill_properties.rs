use agon_modules::agents::{Skill, SkillChange, SkillChangeOrigin};
use agon_modules::workspaces::{CreateWorkspaceRequest, WorkspaceProofs};
use agon_shared::ids::WorkspaceId;
use axum::http::StatusCode;
use chrono::DateTime;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::fixtures::{
    Account, create_account, sealed_key_for,
};
use crate::support::server_properties::library_fixtures::{
    CHANGED_DETAILS, list_skills, sample_skill, save_skill,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const SHARING_CASES: u32 = 8;
const MOST_CHANGES: usize = 4;
const ADDED_COPY: &str = ".6e6577";

fn skill_with_history(change_count: usize) -> Skill {
    let mut skill = sample_skill("ios-release");
    for position in 0..change_count {
        skill.history.push(SkillChange {
            origin: SkillChangeOrigin::PersonEdit,
            saved_at: DateTime::UNIX_EPOCH,
            replaced_instructions: format!("{CHANGED_DETAILS}{position}"),
            replaced_proof: None,
        });
    }
    skill
}

fn add_copies(skill: &Skill) -> Skill {
    let mut shared = skill.clone();
    shared.instructions.push_str(ADDED_COPY);
    for change in &mut shared.history {
        change.replaced_instructions.push_str(ADDED_COPY);
    }
    shared
}

async fn create_with_shared(
    test: &TestServer,
    account: &Account,
    shared: Skill,
) -> StatusCode {
    let request = CreateWorkspaceRequest {
        name: "personal".to_owned(),
        sealed_workspace_key: sealed_key_for(WorkspaceId(Uuid::new_v4())),
        shared_skills: vec![shared],
        proofs: WorkspaceProofs::default(),
    };
    test.post(&account.owner, "/workspaces", &request)
        .await
        .status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SHARING_CASES))]

    #[test]
    fn test_share_skills_property_a_new_workspace_only_adds_copies(
        change_count in 0..MOST_CHANGES,
        other_name in "[a-z]{3,9}",
    ) {
        let test = TestServer::start();
        let skill = skill_with_history(change_count);
        let shared = add_copies(&skill);
        let sent = Skill { name: other_name, ..shared.clone() };
        let (status, stored) = block_on(async {
            let account = create_account(&test).await;
            save_skill(&test, &account, &skill).await;
            let status = create_with_shared(&test, &account, sent).await;
            (status, list_skills(&test, &account).await)
        });

        prop_assert_eq!(status, StatusCode::CREATED);
        prop_assert_eq!(stored, vec![shared]);
    }

    #[test]
    fn test_share_skills_property_no_text_is_replaced(
        change_count in 0..MOST_CHANGES,
        replaced_text in "[a-z0-9:.-]{0,30}",
    ) {
        prop_assume!(!replaced_text.starts_with(CHANGED_DETAILS));
        let test = TestServer::start();
        let skill = skill_with_history(change_count);
        let mut sent = add_copies(&skill);
        match sent.history.last_mut() {
            Some(change) => change.replaced_instructions = replaced_text,
            None => sent.instructions = replaced_text,
        }
        let (status, stored, workspace_count) = block_on(async {
            let account = create_account(&test).await;
            save_skill(&test, &account, &skill).await;
            let status = create_with_shared(&test, &account, sent).await;
            let state = test.server.snapshot_state();
            let book = state.expect("the state is readable").workspace_book;
            let workspace_count = book.list().count();
            (status, list_skills(&test, &account).await, workspace_count)
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
        prop_assert_eq!(stored, vec![skill]);
        prop_assert_eq!(workspace_count, 1);
    }
}
