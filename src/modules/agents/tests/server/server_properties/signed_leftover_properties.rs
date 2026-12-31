use agon_modules::agents::{Rule, Skill};
use agon_modules::devices::StoredState;
use agon_modules::projects::Project;
use agon_shared::encryption::{DeviceIdentity, SignedItem, prove_item};
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use proptest::prelude::*;

use crate::support::entity_strategies::sample_time;
use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, project_path,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, create_project,
};
use crate::support::server_properties::library_access_fixtures::save_library;
use crate::support::server_properties::library_fixtures::{
    list_rules, list_skills,
};
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::{TestServer, block_on};

const SIGNED_CASES: u32 = 8;
const MOST_PROJECTS: usize = 3;

fn sign_library(state: &mut StoredState, signer: &DeviceIdentity) {
    for rule in state.rules.values_mut() {
        rule.proof = prove_item(signer, &*rule, sample_time()).ok();
    }
    for skill in state.skills.values_mut() {
        skill.proof = prove_item(signer, &*skill, sample_time()).ok();
    }
}

async fn list_first(test: &TestServer, account: &Account) -> (Rule, Skill) {
    let mut rules = list_rules(test, account).await;
    let mut skills = list_skills(test, account).await;
    (rules.remove(0), skills.remove(0))
}

fn count_projects(scope: &Scope) -> usize {
    match &scope.projects {
        ProjectScope::OnlyProjects { projects } => projects.len(),
        ProjectScope::AllProjects => 0,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SIGNED_CASES))]

    #[test]
    fn test_forget_projects_in_scopes_property_signed_items_never_change(
        project_count in 1..=MOST_PROJECTS,
        deleted in any::<prop::sample::Index>(),
        is_signed in any::<bool>(),
    ) {
        let (before, after) = block_on(async {
            let started = TestServer::start();
            let account = create_account(&started).await;
            let mut projects: Vec<Project> = Vec::new();
            for _ in 0..project_count {
                projects.push(create_project(&started, &account).await);
            }
            let scope = Scope {
                workspaces: WorkspaceScope::AllWorkspaces,
                projects: ProjectScope::OnlyProjects {
                    projects: projects.iter().map(|named| named.id).collect(),
                },
            };
            save_library(&started, &account, &scope).await;
            let test = restart_after_change(&started, |state| {
                if is_signed {
                    sign_library(state, &account.owner);
                }
            });
            let before = list_first(&test, &account).await;
            let path = project_path(projects[deleted.index(project_count)].id);
            assert_deleted(&test.delete(&account.owner, &path).await);
            (before, list_first(&test, &account).await)
        });

        prop_assert_eq!(before.0.proof().is_some(), is_signed);
        if is_signed {
            prop_assert_eq!(after, before);
        } else {
            for scope in [&after.0.scope, &after.1.scope] {
                prop_assert_eq!(count_projects(scope), project_count - 1);
            }
        }
    }
}
