use agon_modules::workspaces::{RenameWorkspaceRequest, Workspace};
use agon_shared::names::validate_name;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;

use crate::made_up_account::{
    MadeUpServer, WORKSPACE_COUNT, any_people, place_people, workspace_number,
};

proptest! {
    #[test]
    fn test_rename_workspace_property_only_its_clients_give_a_valid_name(
        people in any_people(),
        place in 0..WORKSPACE_COUNT,
        name in prop_oneof!["[a-z0-9-]{1,40}", "[a-z]{41,50}", "\\PC{0,5}"],
    ) {
        let (account, identities) = place_people(&people);
        let workspace_id = workspace_number(place);
        let path = format!("/workspaces/{}/name", workspace_id.0);
        let request = RenameWorkspaceRequest { name: name.clone() };

        for (person, identity) in people.iter().zip(&identities) {
            let server = MadeUpServer::with(account.clone());

            let answer =
                server.ask(identity, &Method::PUT, &path, &request);

            let after = server.account();
            let is_let_through = person.is_client && !person.is_revoked;
            let is_valid = validate_name(&name).is_ok();
            if is_let_through && is_valid && person.places[place] {
                let renamed: Workspace = answer.read();
                prop_assert_eq!(&renamed.name, &name);
                prop_assert_eq!(after.book.find(workspace_id), Some(&renamed));
                prop_assert_eq!(server.records().len(), 1);
            } else {
                let expected = if is_let_through && !is_valid {
                    StatusCode::UNPROCESSABLE_ENTITY
                } else {
                    StatusCode::FORBIDDEN
                };
                prop_assert_eq!(answer.status, expected);
                prop_assert_eq!(&after, &account);
            }
        }
    }
}
