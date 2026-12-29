use std::sync::Arc;

use agon_modules::workspaces::{
    CreateWorkspaceRequest, WORKSPACES, Workspace,
};
use agon_shared::ids::WorkspaceId;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;
use uuid::Uuid;

use crate::made_up_account::{
    Answer, MadeUpServer, WORKSPACE_COUNT, any_people, identity_number,
    key_number, place_people, workspace_number,
};

const NAME: &str = "[a-z0-9-]{1,40}";
const NEW_NUMBER: u128 = 77;

fn wanted(
    workspace_id: WorkspaceId,
    name: &str,
    shared_skills: Vec<String>,
) -> CreateWorkspaceRequest<Vec<String>> {
    CreateWorkspaceRequest {
        name: name.to_owned(),
        sealed_workspace_key: key_number(workspace_id, 0),
        shared_skills,
    }
}

fn create(
    server: &Arc<MadeUpServer>,
    sender: usize,
    request: &CreateWorkspaceRequest<Vec<String>>,
) -> Answer {
    let sender = identity_number(sender);
    server.ask(&sender, &Method::POST, WORKSPACES, request)
}

proptest! {
    #[test]
    fn test_create_workspace_property_only_its_creator_is_in_it(
        people in any_people(),
        name in NAME,
        skills in proptest::collection::vec("[a-z]{1,8}", 0..3),
    ) {
        let (account, identities) = place_people(&people);
        let new_id = WorkspaceId(Uuid::from_u128(NEW_NUMBER));
        for (sender, person) in people.iter().enumerate() {
            let server = MadeUpServer::with(account.clone());
            let request = wanted(new_id, &name, skills.clone());

            let answer = create(&server, sender, &request);

            let after = server.account();
            if person.is_revoked || !person.is_client {
                prop_assert_eq!(answer.status, StatusCode::FORBIDDEN);
                prop_assert_eq!(&after, &account);
                continue;
            }
            prop_assert_eq!(answer.status, StatusCode::CREATED);
            let created: Workspace = answer.read();
            prop_assert_eq!(&created.name, &name);
            prop_assert_eq!(after.book.find(new_id), Some(&created));
            prop_assert_eq!(&after.shared_skills, &skills);
            for (other, identity) in identities.iter().enumerate() {
                let device_id = identity.device_id();
                let has_key =
                    after.book.find_key(&device_id, new_id).is_some();
                let is_in = after.is_in(&device_id, new_id);
                prop_assert_eq!(is_in, other == sender);
                prop_assert_eq!(has_key, other == sender);
            }
            prop_assert_eq!(
                server.records(),
                vec![format!("Created workspace {name}")]
            );
        }
    }

    #[test]
    fn test_create_workspace_property_a_refused_one_changes_nothing(
        people in any_people(),
        name in NAME,
        bad_name in "[A-Z ]{0,5}",
        place in 0..WORKSPACE_COUNT,
    ) {
        let (mut account, identities) = place_people(&people);
        let sender = identities[0].device_id();
        let device = account.devices.get_mut(&sender).expect("they exist");
        device.is_client = true;
        device.is_revoked = false;
        let new_id = WorkspaceId(Uuid::from_u128(NEW_NUMBER));
        let foreign_skill = vec![String::new()];
        let refused = [
            (
                wanted(workspace_number(place), &name, Vec::new()),
                StatusCode::CONFLICT,
            ),
            (
                wanted(new_id, &bad_name, Vec::new()),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
            (wanted(new_id, &name, foreign_skill), StatusCode::FORBIDDEN),
        ];

        for (request, expected) in refused {
            let server = MadeUpServer::with(account.clone());

            let answer = create(&server, 0, &request);

            prop_assert_eq!(answer.status, expected);
            prop_assert_eq!(server.account(), account.clone());
            prop_assert!(server.records().is_empty());
        }
    }

    #[test]
    fn test_list_workspaces_property_shows_only_the_own_ones(
        people in any_people(),
    ) {
        let (account, identities) = place_people(&people);
        let server = MadeUpServer::with(account);

        for (person, identity) in people.iter().zip(&identities) {
            let answer = server.ask(identity, &Method::GET, WORKSPACES, &());

            if person.is_revoked {
                prop_assert_eq!(answer.status, StatusCode::FORBIDDEN);
                continue;
            }
            let shown: Vec<Workspace> = answer.read();
            let shown: Vec<WorkspaceId> =
                shown.iter().map(|workspace| workspace.id).collect();
            let own: Vec<WorkspaceId> = (0..WORKSPACE_COUNT)
                .filter(|place| person.places[*place])
                .map(workspace_number)
                .collect();
            prop_assert_eq!(shown, own);
        }
    }

    #[test]
    fn test_create_workspace_property_nobody_enters_without_a_signature(
        people in any_people(),
        name in NAME,
        stranger in 100_usize..200,
    ) {
        let (account, _) = place_people(&people);
        let server = MadeUpServer::with(account.clone());
        let new_id = WorkspaceId(Uuid::from_u128(NEW_NUMBER));
        let request = wanted(new_id, &name, Vec::new());
        let body = serde_json::to_vec(&request).expect("it encodes");

        let unsigned = server.send(&Method::POST, WORKSPACES, body, None);
        let unknown = create(&server, stranger, &request);

        prop_assert_eq!(unsigned.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(server.account(), account);
    }
}
