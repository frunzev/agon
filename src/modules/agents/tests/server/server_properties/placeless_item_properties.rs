use agon_modules::agents::{Rule, SaveRuleRequest, SaveSkillRequest, Skill};
use agon_modules::devices::StoredState;
use agon_shared::ids::ProjectId;
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, project_path, save_project_in,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, create_project,
};
use crate::support::server_properties::library_access_fixtures::{
    Library, list_library, save_library,
};
use crate::support::server_properties::library_fixtures::{
    list_rules, list_skills, rule_path, skill_path, switch_rule_off,
};
use crate::support::server_properties::placed_account::{
    FOUNDER, MOST_WORKSPACES, PlacedAccount, any_memberships,
    is_in_every_used_workspace, leave_unmarked_places, open_placed_account,
};
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::{TestServer, block_on};

const PLACELESS_CASES: u32 = 8;
const TEXT_PATTERN: &str = "[a-z]{3,20}";

#[derive(Clone, Copy, Debug)]
enum NewPlace {
    Same,
    Nowhere,
    MissingProject,
    KnownProject,
}

fn any_new_place() -> impl Strategy<Value = NewPlace> {
    prop_oneof![
        Just(NewPlace::Same),
        Just(NewPlace::Nowhere),
        Just(NewPlace::MissingProject),
        Just(NewPlace::KnownProject),
    ]
}

fn any_place_order() -> impl Strategy<Value = Vec<usize>> {
    let places: Vec<usize> = (0..MOST_WORKSPACES).collect();
    Just(places).prop_shuffle()
}

fn only_for(projects: Vec<ProjectId>) -> Scope {
    Scope {
        workspaces: WorkspaceScope::AllWorkspaces,
        projects: ProjectScope::OnlyProjects { projects },
    }
}

fn aim_at(
    new_place: NewPlace,
    stored_scope: &Scope,
    known_id: ProjectId,
) -> Scope {
    match new_place {
        NewPlace::Same => stored_scope.clone(),
        NewPlace::Nowhere => only_for(Vec::new()),
        NewPlace::MissingProject => only_for(vec![ProjectId(Uuid::new_v4())]),
        NewPlace::KnownProject => only_for(vec![known_id]),
    }
}

async fn list_items(
    test: &TestServer,
    account: &Account,
) -> (Vec<Skill>, Vec<Rule>) {
    let skills = list_skills(test, account).await;
    (skills, list_rules(test, account).await)
}

fn forget_every_project(state: &mut StoredState) {
    for skill in state.skills.values_mut() {
        skill.scope = only_for(Vec::new());
    }
    for rule in state.rules.values_mut() {
        rule.scope = only_for(Vec::new());
    }
}

async fn save_placed_projects(
    test: &TestServer,
    placed: &PlacedAccount,
) -> Vec<ProjectId> {
    let founder = &placed.devices[FOUNDER];
    let mut project_ids = Vec::new();
    for workspace_id in &placed.workspace_ids {
        let project = save_project_in(test, founder, *workspace_id).await;
        project_ids.push(project.id);
    }
    project_ids
}

async fn list_devices_reaching(
    test: &TestServer,
    placed: &PlacedAccount,
    library: &Library,
) -> Vec<[bool; 3]> {
    let mut reaching = Vec::new();
    for device in &placed.devices {
        let seen = list_library(test, device).await;
        let switched = switch_rule_off(test, device, library.rule.id).await;
        reaching.push([
            seen.skills.contains(&library.skill.id),
            seen.rules.contains(&library.rule.id),
            switched == StatusCode::OK,
        ]);
    }
    reaching
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PLACELESS_CASES))]

    #[test]
    fn test_forget_projects_in_scopes_property_an_item_stays_where_it_was(
        memberships in any_memberships(),
        place_order in any_place_order(),
        most_named in 1..=MOST_WORKSPACES,
    ) {
        let workspace_count = memberships[FOUNDER].len();
        let mut named_places = place_order;
        named_places.retain(|place| *place < workspace_count);
        named_places.truncate(most_named);
        let last_place = named_places[named_places.len() - 1];

        let reaching = block_on(async {
            let test = TestServer::start();
            let placed = open_placed_account(&test, &memberships).await;
            let founder = &placed.devices[FOUNDER];
            let project_ids = save_placed_projects(&test, &placed).await;
            let named_ids: Vec<ProjectId> =
                named_places.iter().map(|at| project_ids[*at]).collect();
            let scope = only_for(named_ids.clone());
            let library = save_library(&test, founder, &scope).await;
            for project_id in named_ids {
                let path = project_path(project_id);
                assert_deleted(&test.delete(&founder.owner, &path).await);
            }
            let test = leave_unmarked_places(&test, &placed, &memberships);
            list_devices_reaching(&test, &placed, &library).await
        });

        for (places, reached) in memberships.iter().zip(reaching) {
            prop_assert_eq!(reached, [places[last_place]; 3]);
        }
    }

    #[test]
    fn test_reaches_scope_property_an_older_leftover_needs_every_workspace(
        memberships in any_memberships(),
    ) {
        let reaching = block_on(async {
            let started = TestServer::start();
            let placed = open_placed_account(&started, &memberships).await;
            let founder = &placed.devices[FOUNDER];
            let everywhere = Scope::everywhere();
            let library = save_library(&started, founder, &everywhere).await;
            let left =
                leave_unmarked_places(&started, &placed, &memberships);
            let test = restart_after_change(&left, forget_every_project);
            list_devices_reaching(&test, &placed, &library).await
        });

        for (device, reached) in reaching.into_iter().enumerate() {
            let is_reached = is_in_every_used_workspace(&memberships, device);
            prop_assert_eq!(reached, [is_reached; 3]);
        }
    }

    #[test]
    fn test_require_scope_saving_property_no_item_gets_a_made_up_place(
        text in TEXT_PATTERN,
        new_place in any_new_place(),
    ) {
        let (statuses, changed, before, after) = block_on(async {
            let test = TestServer::start();
            let account = create_account(&test).await;
            let kept_id = create_project(&test, &account).await.id;
            let lost_id = create_project(&test, &account).await.id;
            let lost_scope = only_for(vec![lost_id]);
            save_library(&test, &account, &lost_scope).await;
            let project_at = project_path(lost_id);
            assert_deleted(&test.delete(&account.owner, &project_at).await);

            let before = list_items(&test, &account).await;
            let (skills, rules) = before.clone();
            let scope = aim_at(new_place, &rules[0].scope, kept_id);
            let skill = Skill {
                summary: text.clone(),
                scope: scope.clone(),
                ..skills[0].clone()
            };
            let rule = Rule {
                title: text,
                scope,
                ..rules[0].clone()
            };
            let skill_request = SaveSkillRequest {
                skill: skill.clone(),
            };
            let rule_request = SaveRuleRequest { rule: rule.clone() };
            let skill_at = skill_path(skill.id);
            let rule_at = rule_path(rule.id);
            let device = &account.owner;
            let statuses = [
                test.put(device, &skill_at, &skill_request).await.status,
                test.put(device, &rule_at, &rule_request).await.status,
            ];
            let changed = (vec![skill], vec![rule]);
            (statuses, changed, before, list_items(&test, &account).await)
        });

        match new_place {
            NewPlace::Same | NewPlace::KnownProject => {
                prop_assert_eq!(statuses, [StatusCode::OK; 2]);
                prop_assert_eq!(after, changed);
            }
            NewPlace::Nowhere | NewPlace::MissingProject => {
                prop_assert_eq!(statuses, [StatusCode::FORBIDDEN; 2]);
                prop_assert_eq!(after, before);
            }
        }
    }
}
