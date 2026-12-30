use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::support::server_properties::deletion_fixtures::{
    assert_deleted, project_path,
};
use crate::support::server_properties::library_access_fixtures::{
    OTHER, OWN, any_placed_scope_pick, build_scope, change_library,
    expect_ids, list_library, open_places, save_library,
};
use crate::support::server_properties::library_fixtures::{
    DELETED_THEN_MISSING, delete_twice, rule_path, skill_path,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const LIBRARY_CASES: u32 = 8;
const MOST_ITEMS: usize = 4;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LIBRARY_CASES))]

    #[test]
    fn test_list_library_property_devices_get_only_what_is_for_them(
        picks in vec(any_placed_scope_pick(), 1..=MOST_ITEMS),
    ) {
        let test = TestServer::start();
        let (saved, seen_by_outsider, seen_by_owner) = block_on(async {
            let (neighbours, places) = open_places(&test).await;
            let owner = &neighbours.owner;
            let mut saved = Vec::new();
            for pick in picks {
                let scope = build_scope(pick, &places);
                saved.push((pick, save_library(&test, owner, &scope).await));
            }
            let outsider = &neighbours.outsider;
            let seen_by_outsider = list_library(&test, outsider).await;
            (saved, seen_by_outsider, list_library(&test, owner).await)
        });

        prop_assert_eq!(seen_by_outsider, expect_ids(&saved, &[OWN]));
        prop_assert_eq!(seen_by_owner, expect_ids(&saved, &[OWN, OTHER]));
    }

    #[test]
    fn test_require_whole_scope_access_property_others_stay_unchanged(
        is_named_by_project in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (statuses, state_before) = block_on(async {
            let (neighbours, places) = open_places(&test).await;
            let projects = if is_named_by_project {
                ProjectScope::OnlyProjects {
                    projects: vec![places.project_ids[OTHER]],
                }
            } else {
                ProjectScope::AllProjects
            };
            let scope = Scope {
                workspaces: WorkspaceScope::OnlyWorkspaces {
                    workspaces: vec![places.workspace_ids[OTHER]],
                },
                projects,
            };
            let owner = &neighbours.owner;
            let library = save_library(&test, owner, &scope).await;
            let state_before = read_state(&test);
            let outsider = &neighbours.outsider;
            (change_library(&test, outsider, &library).await, state_before)
        });

        for status in statuses {
            prop_assert_eq!(status, StatusCode::FORBIDDEN);
        }
        prop_assert_eq!(read_state(&test), state_before);
    }

    #[test]
    fn test_delete_library_property_only_members_delete_an_orphan(
        named in select(vec![vec![OWN], vec![OTHER], vec![OWN, OTHER]]),
    ) {
        let test = TestServer::start();
        let (is_seen, by_outsider, by_owner) = block_on(async {
            let (neighbours, places) = open_places(&test).await;
            let owner = &neighbours.owner;
            let project_id = places.project_ids[named[0]];
            let named_ids = named.iter().map(|at| places.workspace_ids[*at]);
            let scope = Scope {
                workspaces: WorkspaceScope::OnlyWorkspaces {
                    workspaces: named_ids.collect(),
                },
                projects: ProjectScope::OnlyProjects {
                    projects: vec![project_id],
                },
            };
            let library = save_library(&test, owner, &scope).await;
            let project_at = project_path(project_id);
            assert_deleted(&test.delete(&owner.owner, &project_at).await);

            let seen = list_library(&test, owner).await;
            let is_seen = seen.rules == [library.rule.id]
                && seen.skills == [library.skill.id];
            let rule_at = rule_path(library.rule.id);
            let skill_at = skill_path(library.skill.id);
            let outsider = &neighbours.outsider.owner;
            let by_outsider = test.delete(outsider, &rule_at).await.status;
            let by_owner = delete_twice(&test, owner, &skill_at).await;
            (is_seen, by_outsider, by_owner)
        });

        prop_assert!(is_seen);
        let expected_by_outsider = if named[0] == OWN {
            StatusCode::NO_CONTENT
        } else {
            StatusCode::FORBIDDEN
        };
        prop_assert_eq!(by_outsider, expected_by_outsider);
        prop_assert_eq!(by_owner, DELETED_THEN_MISSING);
    }
}
