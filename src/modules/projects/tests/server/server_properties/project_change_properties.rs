use agon_modules::projects::{AgentAccess, Project, Repository};
use agon_shared::encryption::ItemProof;
use agon_shared::policies::ApprovalPolicy;
use axum::http::StatusCode;
use chrono::Utc;
use proptest::prelude::*;

use crate::support::server_properties::device_place_fixtures::{
    DevicePlace, FOLDER_PATTERN, folder_on, pair_computer, save_project,
};
use crate::support::server_properties::fixtures::{Account, sample_project};
use crate::support::server_properties::library_access_fixtures::OTHER_NAME;
use crate::support::server_properties::outsider_access_properties::{
    Neighbours, start_neighbours,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const CHANGE_CASES: u32 = 4;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";
const OTHER_BRANCH_PATTERN: &str = "next-[a-z0-9]{1,8}";
const POLICIES: [ApprovalPolicy; 2] = [
    ApprovalPolicy::AskBeforeRiskyActions,
    ApprovalPolicy::NeverAsk,
];

async fn share_project_with_folder(
    test: &TestServer,
    place: DevicePlace,
    folder: &str,
) -> (Neighbours, Project) {
    let neighbours = start_neighbours(test, OTHER_NAME).await;
    let computer_id = pair_computer(test, &neighbours, place).await;
    let mut project = sample_project(neighbours.owner.workspace_id);
    project.repositories.push(folder_on(&computer_id, folder));
    let saved = save_project(test, &neighbours.owner, &project).await;
    assert_eq!(saved, StatusCode::OK);
    (neighbours, project)
}

fn list_changed_repositories(
    [remote, folder]: [&Repository; 2],
    other_branch: &str,
) -> Vec<Vec<Repository>> {
    let on_other_branch = |repository: &Repository| Repository {
        default_branch: other_branch.to_owned(),
        ..repository.clone()
    };
    let open_to_pushes = |repository: &Repository| Repository {
        agent_access: AgentAccess::PushAfterApproval,
        ..repository.clone()
    };
    vec![
        vec![folder.clone()],
        vec![folder.clone(), remote.clone()],
        vec![on_other_branch(remote), folder.clone()],
        vec![remote.clone(), on_other_branch(folder)],
        vec![open_to_pushes(remote), folder.clone()],
        vec![remote.clone(), open_to_pushes(folder)],
    ]
}

fn list_small_changes(project: &Project, other_branch: &str) -> Vec<Project> {
    let remote_and_folder =
        [&project.repositories[0], &project.repositories[1]];
    let changed_lists =
        list_changed_repositories(remote_and_folder, other_branch);
    let mut changes = Vec::new();
    for repositories in changed_lists {
        changes.push(Project {
            repositories,
            ..project.clone()
        });
    }
    for policy in POLICIES {
        changes.push(Project {
            approval_policy: Some(policy),
            ..project.clone()
        });
    }
    changes
}

async fn save_each(
    test: &TestServer,
    account: &Account,
    projects: &[Project],
) -> Vec<StatusCode> {
    let mut statuses = Vec::new();
    for project in projects {
        statuses.push(save_project(test, account, project).await);
    }
    statuses
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_is_rename_property_a_guest_only_renames_beside_a_foreign_folder(
        is_in_shared in any::<bool>(),
        folder in FOLDER_PATTERN,
        other_branch in OTHER_BRANCH_PATTERN,
        name in NAME_PATTERN,
        is_signed in any::<bool>(),
    ) {
        let test = TestServer::start();
        let place = DevicePlace { is_in_shared, is_in_other: true };
        let (neighbours, project) =
            block_on(share_project_with_folder(&test, place, &folder));
        let guest = &neighbours.outsider;
        let proof = is_signed.then(|| ItemProof {
            signed_by: guest.owner.device_id(),
            signed_at: Utc::now(),
            signature: vec![1],
        });
        let renamed = Project { name, proof, ..project };
        let changes = list_small_changes(&renamed, &other_branch);
        let before = read_state(&test);

        let first_attempts = block_on(save_each(&test, guest, &changes));
        let after_attempts = read_state(&test);
        let renaming = block_on(save_project(&test, guest, &renamed));
        let later_attempts = block_on(save_each(&test, guest, &changes));
        let after_renaming = read_state(&test);
        let by_owner =
            block_on(save_each(&test, &neighbours.owner, &changes));

        let refused = vec![StatusCode::FORBIDDEN; changes.len()];
        prop_assert_eq!(&first_attempts, &refused);
        prop_assert_eq!(&after_attempts, &before);
        prop_assert_eq!(renaming, StatusCode::OK);
        prop_assert_eq!(&later_attempts, &refused);
        let expected = Project {
            name: renamed.name.clone(),
            proof: renamed.proof.clone(),
            ..before.projects[&renamed.id].clone()
        };
        prop_assert_eq!(&after_renaming.projects[&renamed.id], &expected);
        prop_assert_eq!(by_owner, vec![StatusCode::OK; changes.len()]);
    }
}
