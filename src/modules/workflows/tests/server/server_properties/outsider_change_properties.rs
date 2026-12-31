use agon_modules::agents::SetRuleEnabledRequest;
use agon_modules::workflows::{SignWorkflowRequest, sign_workflow};
use axum::http::{Method, StatusCode};
use chrono::Utc;
use proptest::prelude::*;

use crate::support::server_properties::library_access_fixtures::{
    Library, ScopePick, aim_library, any_placed_scope_pick, build_scope,
    is_only_for_own, open_places, save_library, without_projects,
};
use crate::support::server_properties::library_attempts::{
    Attempt, KINDS, WORKFLOW, accepted_with, expect_attempt, expect_attempts,
    list_paths_of_items, list_paths_of_kinds, only_for, refused_with,
    send_attempt, send_library, workflow_path,
};
use crate::support::server_properties::library_fixtures::{
    rule_path, skill_path,
};
use crate::support::server_properties::outsider_access_properties::Neighbours;
use crate::support::server_properties::test_client::{
    TestServer, block_on, encode_json,
};

const CHANGE_CASES: u32 = 12;

async fn share_library(
    test: &TestServer,
    pick: ScopePick,
) -> (Neighbours, Library) {
    let (neighbours, places) = open_places(test).await;
    let scope = build_scope(pick, &places);
    let library = save_library(test, &neighbours.owner, &scope).await;
    (neighbours, library)
}

async fn attempt_by_both(
    test: &TestServer,
    neighbours: &Neighbours,
    method: Method,
    path: &str,
    bodies: [Vec<u8>; 2],
) -> [Attempt; 2] {
    let outsider = &neighbours.outsider.owner;
    let owner = &neighbours.owner.owner;
    let [by_outsider, by_owner] = bodies;
    [
        send_attempt(test, outsider, method.clone(), path, by_outsider).await,
        send_attempt(test, owner, method, path, by_owner).await,
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_update_library_property_an_outsider_takes_nothing_away(
        pick in any_placed_scope_pick(),
        is_posted in any::<bool>(),
    ) {
        let test = TestServer::start();
        let attempts = block_on(async {
            let (neighbours, library) = share_library(&test, pick).await;
            let outsider = &neighbours.outsider;
            let own = only_for(outsider.workspace_id);
            let taken = aim_library(&library, &own);
            let (method, paths) = if is_posted {
                (Method::POST, list_paths_of_kinds())
            } else {
                (Method::PUT, list_paths_of_items(&library))
            };
            send_library(&test, &outsider.owner, method, paths, &taken).await
        });

        let mut expected = expect_attempts(pick, [StatusCode::OK; KINDS]);
        if is_posted {
            expected[WORKFLOW] = refused_with(StatusCode::CONFLICT);
        }
        prop_assert_eq!(attempts, expected);
    }

    #[test]
    fn test_set_rule_enabled_property_switching_needs_every_workspace(
        pick in any_placed_scope_pick(),
        enabled in any::<bool>(),
    ) {
        let test = TestServer::start();
        let attempts = block_on(async {
            let (neighbours, library) = share_library(&test, pick).await;
            let path = format!("{}/enabled", rule_path(library.rule.id));
            let body = encode_json(&SetRuleEnabledRequest {
                enabled,
                proof: None,
            });
            let bodies = [body.clone(), body];
            attempt_by_both(&test, &neighbours, Method::PUT, &path, bodies)
                .await
        });

        let by_outsider = expect_attempt(pick, StatusCode::OK);
        let by_owner = accepted_with(StatusCode::OK);
        prop_assert_eq!(attempts, [by_outsider, by_owner]);
    }

    #[test]
    fn test_undo_skill_change_property_undoing_needs_every_workspace(
        pick in any_placed_scope_pick(),
    ) {
        let test = TestServer::start();
        let attempts = block_on(async {
            let (neighbours, library) = share_library(&test, pick).await;
            let path = format!("{}/undo", skill_path(library.skill.id));
            let bodies = [Vec::new(), Vec::new()];
            attempt_by_both(&test, &neighbours, Method::POST, &path, bodies)
                .await
        });

        let nothing_to_undo = refused_with(StatusCode::CONFLICT);
        let by_outsider = if is_only_for_own(pick) {
            refused_with(StatusCode::CONFLICT)
        } else {
            refused_with(StatusCode::FORBIDDEN)
        };
        prop_assert_eq!(attempts, [by_outsider, nothing_to_undo]);
    }

    #[test]
    fn test_delete_library_property_deleting_needs_every_workspace(
        pick in any_placed_scope_pick(),
    ) {
        let test = TestServer::start();
        let attempts_of_kinds = block_on(async {
            let (neighbours, library) = share_library(&test, pick).await;
            let mut attempts_of_kinds = Vec::new();
            for path in list_paths_of_items(&library) {
                let method = Method::DELETE;
                let bodies = [Vec::new(), Vec::new()];
                let attempts =
                    attempt_by_both(&test, &neighbours, method, &path, bodies);
                attempts_of_kinds.push(attempts.await);
            }
            attempts_of_kinds
        });

        let expected = expect_attempts(pick, [StatusCode::NO_CONTENT; KINDS]);
        for (attempts, by_outsider) in
            attempts_of_kinds.into_iter().zip(expected)
        {
            let by_owner = if by_outsider.changed_state {
                refused_with(StatusCode::NOT_FOUND)
            } else {
                accepted_with(StatusCode::NO_CONTENT)
            };
            prop_assert_eq!(attempts, [by_outsider, by_owner]);
        }
    }

    #[test]
    fn test_sign_workflow_property_signing_needs_every_workspace(
        pick in any_placed_scope_pick(),
    ) {
        let test = TestServer::start();
        let attempts = block_on(async {
            let (neighbours, library) = share_library(&test, pick).await;
            let path = format!("{}/signature", workflow_path(&library));
            let signers = [&neighbours.outsider, &neighbours.owner];
            let bodies = signers.map(|account| {
                let signature = sign_workflow(
                    &account.owner,
                    &library.workflow,
                    Utc::now(),
                )
                .expect("signs");
                encode_json(&SignWorkflowRequest { signature })
            });
            attempt_by_both(&test, &neighbours, Method::POST, &path, bodies)
                .await
        });

        let by_outsider =
            expect_attempt(without_projects(pick), StatusCode::OK);
        let by_owner = accepted_with(StatusCode::OK);
        prop_assert_eq!(attempts, [by_outsider, by_owner]);
    }
}
