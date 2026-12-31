use std::sync::Arc;

use agon_modules::workspaces::{
    CreateWorkspaceRequest, WORKSPACES, Workspace, WorkspaceProofs,
};
use agon_shared::ids::WorkspaceId;
use axum::http::{Method, StatusCode};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::made_up_account::{
    Answer, MadeUpServer, MadeUpSkill, WORKSPACE_COUNT, any_people,
    identity_number, key_number, place_people, workspace_number,
};

const NAME: &str = "[a-z0-9-]{1,40}";
const NEW_NUMBER: u128 = 77;
const MOST_SKILLS: usize = 4;

fn new_workspace_id() -> WorkspaceId {
    WorkspaceId(Uuid::from_u128(NEW_NUMBER))
}

fn any_skill() -> impl Strategy<Value = MadeUpSkill> {
    let only_in = prop_oneof![
        3 => Just(None),
        2 => (0..WORKSPACE_COUNT).prop_map(|place| {
            Some(workspace_number(place))
        }),
        1 => Just(Some(new_workspace_id())),
    ];
    ("[a-z]{1,8}", only_in)
        .prop_map(|(text, only_in)| MadeUpSkill { text, only_in })
}

fn wanted(
    workspace_id: WorkspaceId,
    name: &str,
    shared_skills: Vec<MadeUpSkill>,
) -> CreateWorkspaceRequest<Vec<MadeUpSkill>> {
    CreateWorkspaceRequest {
        name: name.to_owned(),
        sealed_workspace_key: key_number(workspace_id, 0),
        shared_skills,
        proofs: WorkspaceProofs::default(),
    }
}

fn create(
    server: &Arc<MadeUpServer>,
    sender: usize,
    request: &CreateWorkspaceRequest<Vec<MadeUpSkill>>,
) -> Answer {
    let sender = identity_number(sender);
    server.ask(&sender, &Method::POST, WORKSPACES, request)
}

proptest! {
    #[test]
    fn test_create_workspace_property_only_its_creator_is_in_it(
        people in any_people(),
        name in NAME,
        skills in vec(any_skill(), 0..MOST_SKILLS),
    ) {
        let (account, identities) = place_people(&people);
        let new_id = new_workspace_id();
        for (sender, person) in people.iter().enumerate() {
            let server = MadeUpServer::with(account.clone());
            let sender_id = identities[sender].device_id();
            let mut reached = skills.clone();
            reached.retain(|skill| account.reaches(&sender_id, skill));
            let request = wanted(new_id, &name, reached.clone());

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
            prop_assert_eq!(&after.shared_skills, &reached);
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
        let new_id = new_workspace_id();
        let foreign_skill = vec![MadeUpSkill {
            text: name.clone(),
            only_in: Some(new_id),
        }];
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
    fn test_create_workspace_property_only_reached_skills_are_shared(
        people in any_people(),
        name in NAME,
        is_in_no_workspace in any::<bool>(),
        skills in vec(any_skill(), 0..MOST_SKILLS),
    ) {
        let (mut account, identities) = place_people(&people);
        let sender = identities[0].device_id();
        let device = account.devices.get_mut(&sender).expect("they exist");
        device.is_client = true;
        device.is_revoked = false;
        if is_in_no_workspace {
            device.workspaces.clear();
        }
        let reaches_all =
            skills.iter().all(|skill| account.reaches(&sender, skill));
        let server = MadeUpServer::with(account.clone());
        let request = wanted(new_workspace_id(), &name, skills.clone());

        let answer = create(&server, 0, &request);

        if reaches_all {
            prop_assert_eq!(answer.status, StatusCode::CREATED);
            prop_assert_eq!(server.account().shared_skills, skills);
        } else {
            prop_assert_eq!(answer.status, StatusCode::FORBIDDEN);
            prop_assert_eq!(server.account(), account);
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
        let new_id = new_workspace_id();
        let request = wanted(new_id, &name, Vec::new());
        let body = serde_json::to_vec(&request).expect("it encodes");

        let unsigned = server.send(&Method::POST, WORKSPACES, body, None);
        let unknown = create(&server, stranger, &request);

        prop_assert_eq!(unsigned.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(unknown.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(server.account(), account);
    }
}
