use agon_shared::names::validate_name;
use agon_workspaces::{
    CreateWorkspaceCommand, CreateWorkspaceRequest, RequestMethod,
    WorkspaceKeyring, answer_create_workspace_command,
};
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::made_up_account::{MadeUpDesk, SHARED_SKILL, wait_for};
use crate::made_up_records::ListedDevice;
use crate::samples::{
    describe_device, fail, hand_chain, new_identity, workspace_number,
};

fn run(
    desk: &MadeUpDesk,
    command: Value,
) -> Result<Result<Value, String>, TestCaseError> {
    let command: CreateWorkspaceCommand =
        serde_json::from_value(command).map_err(fail)?;
    let answer = wait_for(answer_create_workspace_command(desk, command))?;
    Ok(answer.map_err(|problem| problem.to_string()))
}

fn any_name() -> impl Strategy<Value = String> {
    prop_oneof!["[a-z0-9-]{1,40}", "[a-z0-9-]{41,50}", ".{0,12}"]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn test_create_workspace_property_the_creator_holds_the_only_key(
        name in any_name(),
        is_hidden in any::<bool>(),
    ) {
        let desk = MadeUpDesk::holding(&[(workspace_number(1), 0)])?;
        desk.records().hides_new_workspaces = is_hidden;

        let command = json!({ "command": "create_workspace", "name": name });
        let answer = run(&desk, command)?;

        if let Err(problem) = validate_name(&name) {
            prop_assert_eq!(answer, Err(problem.to_string()));
            prop_assert!(desk.list_requests().is_empty());
            return Ok(());
        }
        let expected = (RequestMethod::Post, "/workspaces".to_owned());
        prop_assert_eq!(desk.list_requests(), vec![expected]);
        let body = desk.records().requests[0].body.clone();
        let sent: CreateWorkspaceRequest<Vec<String>> =
            serde_json::from_slice(&body).map_err(fail)?;
        prop_assert_eq!(&sent.name, &name);
        let id = sent.sealed_workspace_key.workspace_id;
        let handed = [sent.sealed_workspace_key];
        let keyring =
            WorkspaceKeyring::open_sealed_keys(&desk.identity, &handed)
                .map_err(fail)?;
        let skill = keyring.open_text(&sent.shared_skills[0]).map_err(fail)?;
        prop_assert_eq!(skill, SHARED_SKILL);
        if is_hidden {
            let problem = format!("workspace {} was not found", id.0);
            prop_assert_eq!(answer, Err(problem));
        } else {
            let created = answer.map_err(fail)?;
            prop_assert_eq!(&created["id"], &json!(id));
            prop_assert_eq!(&created["name"], &json!(name));
        }
    }

    #[test]
    fn test_rename_workspace_property_a_bad_name_never_reaches_the_server(
        name in any_name(),
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, 0)])?;

        let answer = run(&desk, json!({
            "command": "rename_workspace", "workspace_id": id, "name": name,
        }))?;

        if let Err(problem) = validate_name(&name) {
            prop_assert_eq!(answer, Err(problem.to_string()));
            prop_assert!(desk.list_requests().is_empty());
            return Ok(());
        }
        prop_assert_eq!(&answer.map_err(fail)?["name"], &json!(name));
        let path = format!("/workspaces/{}/name", id.0);
        prop_assert_eq!(
            desk.list_requests(), vec![(RequestMethod::Put, path)]
        );
        let body = desk.records().requests[0].body.clone();
        let sent: Value = serde_json::from_slice(&body).map_err(fail)?;
        prop_assert_eq!(sent, json!({ "name": name }));
    }

    #[test]
    fn test_delete_workspace_property_shows_the_answer_of_the_server(
        status in proptest::option::of(400_u16..600),
    ) {
        let id = workspace_number(1);
        let desk = MadeUpDesk::holding(&[(id, 0)])?;
        desk.records().refusals.extend(status);

        let answer = run(&desk, json!({
            "command": "delete_workspace", "workspace_id": id,
        }))?;

        let path = format!("/workspaces/{}", id.0);
        prop_assert_eq!(
            desk.list_requests(), vec![(RequestMethod::Delete, path)]
        );
        let expected = match status {
            None => Ok(Value::Null),
            Some(status) => {
                Err(format!("the app server answered {status}: refused"))
            }
        };
        prop_assert_eq!(answer, expected);
    }

    #[test]
    fn test_list_workspaces_property_counts_only_proven_runners(
        project_places in vec(0_usize..4, 0..6),
        devices in vec(any::<[bool; 4]>(), 0..5),
    ) {
        let (id, other_id) = (workspace_number(0), workspace_number(1));
        let desk = MadeUpDesk::holding(&[(id, 0), (other_id, 0)])?;
        let keyring = desk.open_keyring().map_err(fail)?;
        let chain = keyring.chain_for(id).map_err(fail)?;
        let mut runner_count = 0;
        for [is_runner, is_let_in, is_revoked, is_proven] in devices {
            let identity = new_identity()?;
            let mut view = describe_device(&identity);
            view.is_runner = is_runner;
            view.is_revoked = is_revoked;
            view.workspaces.push(id);
            if is_proven {
                let handed = hand_chain(&identity, &identity, id, chain)?;
                view.workspace_proofs.insert(id, handed.membership_proof);
            }
            let counts = is_runner && is_let_in && !is_revoked && is_proven;
            runner_count += usize::from(counts);
            desk.records().listed.push(ListedDevice {
                view, is_let_in, is_removed_here: false,
            });
        }
        let places = project_places.iter().copied().map(workspace_number);
        desk.records().project_workspaces = places.collect();

        let answer = run(&desk, json!({ "command": "list_workspaces" }))?
            .map_err(fail)?;

        let count = |number: usize| {
            project_places.iter().filter(|place| **place == number).count()
        };
        let workspaces = desk.records().saved.workspaces.clone();
        prop_assert_eq!(answer, json!([
            {
                "workspace": workspaces[0],
                "project_count": count(0),
                "runner_count": runner_count,
            },
            {
                "workspace": workspaces[1],
                "project_count": count(1),
                "runner_count": 0,
            },
        ]));
    }
}
