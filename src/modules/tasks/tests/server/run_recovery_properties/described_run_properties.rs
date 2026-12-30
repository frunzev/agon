use agon_modules::agents::SkillImprovement;
use agon_modules::projects::{PROJECTS, Project, SaveProjectRequest};
use agon_modules::tasks::RunnerTarget;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::approval_decisions::any_decision;
use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, start_task,
};
use crate::support::server_properties::fixtures::{
    create_account, one_agent_task, sample_project,
};
use crate::support::server_properties::library_fixtures::{
    list_skills, skill_path,
};
use crate::support::server_properties::skill_improvement_fixtures::{
    decide, list_approvals, propose, start_with_skill,
};
use crate::support::server_properties::test_client::{TestServer, block_on};
use agon_modules::devices::AuditView;

const DESCRIPTION_CASES: u32 = 6;
const PROJECT_NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(DESCRIPTION_CASES))]

    #[test]
    fn test_describe_run_detail_property_an_empty_project_is_named(
        project_name in PROJECT_NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let detail = block_on(async {
            let account = create_account(&test).await;
            let project = Project {
                name: project_name.clone(),
                repositories: Vec::new(),
                ..sample_project(account.workspace_id)
            };
            let project_id = project.id;
            let request = SaveProjectRequest { project };
            let saved = test.post(&account.owner, PROJECTS, &request).await;
            assert_eq!(saved.status, StatusCode::OK, "{saved:?}");
            let target = RunnerTarget::AnyFreeRunner;
            let task = one_agent_task(project_id, target, None);
            start_task(&test, &account, task).await;
            let audit: AuditView =
                test.get(&account.owner, "/audit").await.json();
            audit.entries.last().and_then(|entry| entry.detail.clone())
        });

        let expected_detail = format!("Ship release 2.4 #1 · {project_name}");
        prop_assert_eq!(detail, Some(expected_detail));
    }

    #[test]
    fn test_save_approved_improvement_property_a_deleted_skill_stays_deleted(
        decision in any_decision(),
    ) {
        let test = TestServer::start();
        let (status, skills, stored_decision) = block_on(async {
            let improvable =
                start_with_skill(&test, SkillImprovement::AskMe).await;
            let account = &improvable.claimed.account;
            let holder = &improvable.claimed.holder;
            propose(&test, holder, &improvable).await;
            let approval = list_approvals(&test, &improvable).await.remove(0);
            let path = skill_path(improvable.skill.id);
            assert_deleted(&test.delete(&account.owner, &path).await);

            let status = decide(&test, &improvable, &approval, decision).await;
            let decided = list_approvals(&test, &improvable).await.remove(0);
            let stored_decision = decided.decision.map(|made| made.decision);
            (status, list_skills(&test, account).await, stored_decision)
        });

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert_eq!(skills, Vec::new());
        prop_assert_eq!(stored_decision, Some(decision));
    }
}
