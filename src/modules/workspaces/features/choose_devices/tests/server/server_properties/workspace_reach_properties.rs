use agon_modules::projects::{AddRepositoryRequest, PROJECTS, Project};
use agon_shared::ids::DeviceId;
use axum::http::StatusCode;
use proptest::option;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, project_path, save_project_in,
};
use crate::support::server_properties::device_place_fixtures::{
    DevicePlace, FOLDER_PATTERN, add_to_workspace, any_place,
    expect_for_guest, folder_on, pair_computer, save_project,
};
use crate::support::server_properties::fixtures::sample_project;
use crate::support::server_properties::library_access_fixtures::OTHER_NAME;
use crate::support::server_properties::outsider_access_properties::{
    Neighbours, start_neighbours,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const REACH_CASES: u32 = 8;
const NAME_PATTERN: &str = "[a-z][a-z0-9-]{0,20}";

fn project_in_folder(
    neighbours: &Neighbours,
    computer_id: &DeviceId,
    folder: &str,
) -> Project {
    Project {
        repositories: vec![folder_on(computer_id, folder)],
        ..sample_project(neighbours.owner.workspace_id)
    }
}

async fn plan_project_on_computer(
    test: &TestServer,
    place: DevicePlace,
    folder: &str,
) -> (Neighbours, DeviceId, Project) {
    let neighbours = start_neighbours(test, OTHER_NAME).await;
    let computer_id = pair_computer(test, &neighbours, place).await;
    let project = project_in_folder(&neighbours, &computer_id, folder);
    (neighbours, computer_id, project)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REACH_CASES))]

    #[test]
    fn test_add_member_property_a_guest_adds_no_device_of_a_foreign_workspace(
        place in any_place(),
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (added, before) = block_on(async {
            let neighbours = start_neighbours(&test, OTHER_NAME).await;
            let computer_id = pair_computer(&test, &neighbours, place).await;
            let guest = &neighbours.outsider;
            let own_id = create_workspace(&test, guest, &name).await;
            let before = read_state(&test);
            let added =
                add_to_workspace(&test, guest, own_id, &computer_id).await;
            (added, before)
        });

        prop_assert_eq!(added, expect_for_guest(place));
        if added != StatusCode::OK {
            prop_assert_eq!(read_state(&test), before);
        }
    }

    #[test]
    fn test_store_project_property_a_folder_needs_every_workspace_of_its_pc(
        place in any_place(),
        folder in FOLDER_PATTERN,
    ) {
        let test = TestServer::start();
        let (by_guest, by_owner) = block_on(async {
            let (neighbours, _, project) =
                plan_project_on_computer(&test, place, &folder).await;
            let guest = &neighbours.outsider;
            let owner = &neighbours.owner;
            let by_guest = save_project(&test, guest, &project).await;
            let by_owner = save_project(&test, owner, &project).await;
            (by_guest, by_owner)
        });

        prop_assert_eq!(by_guest, expect_for_guest(place));
        prop_assert_eq!(by_owner, StatusCode::OK);
    }

    #[test]
    fn test_store_project_property_a_guest_changes_all_but_a_foreign_folder(
        place in any_place(),
        folder in FOLDER_PATTERN,
        next_folder in option::of(FOLDER_PATTERN),
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (project, changed, by_guest, listed) = block_on(async {
            let (neighbours, computer_id, project) =
                plan_project_on_computer(&test, place, &folder).await;
            save_project(&test, &neighbours.owner, &project).await;
            let chosen_folder = next_folder.unwrap_or(folder);
            let changed = Project {
                name,
                repositories: vec![folder_on(&computer_id, &chosen_folder)],
                ..project.clone()
            };
            let guest = &neighbours.outsider;
            let by_guest = save_project(&test, guest, &changed).await;
            let listed: Vec<Project> =
                test.get(&guest.owner, PROJECTS).await.json();
            (project, changed, by_guest, listed)
        });

        let expected = if changed.repositories == project.repositories {
            StatusCode::OK
        } else {
            expect_for_guest(place)
        };
        prop_assert_eq!(by_guest, expected);
        let is_saved = expected == StatusCode::OK;
        let expected_project = if is_saved { changed } else { project };
        prop_assert_eq!(listed, vec![expected_project]);
    }

    #[test]
    fn test_append_repository_property_a_folder_needs_every_workspace_too(
        place in any_place(),
        folder in FOLDER_PATTERN,
    ) {
        let test = TestServer::start();
        let added = block_on(async {
            let neighbours = start_neighbours(&test, OTHER_NAME).await;
            let computer_id = pair_computer(&test, &neighbours, place).await;
            let guest = &neighbours.outsider;
            let project =
                save_project_in(&test, guest, guest.workspace_id).await;
            let path = format!("{}/repositories", project_path(project.id));
            let request = AddRepositoryRequest {
                repository: folder_on(&computer_id, &folder), proof: None, };
            test.post(&guest.owner, &path, &request).await.status
        });

        prop_assert_eq!(added, expect_for_guest(place));
    }

    #[test]
    fn test_store_project_property_a_folder_of_no_known_computer_is_refused(
        device_text in "[a-f0-9]{12}",
        folder in FOLDER_PATTERN,
    ) {
        let test = TestServer::start();
        let saved = block_on(async {
            let neighbours = start_neighbours(&test, OTHER_NAME).await;
            let unknown_id = DeviceId(device_text);
            let project =
                project_in_folder(&neighbours, &unknown_id, &folder);
            save_project(&test, &neighbours.owner, &project).await
        });

        prop_assert_eq!(saved, StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_store_project_property_a_guest_takes_no_foreign_project(
        name in NAME_PATTERN,
        own_name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (statuses, before) = block_on(async {
            let neighbours = start_neighbours(&test, OTHER_NAME).await;
            let other_id = neighbours.other_workspace_id;
            let project =
                save_project_in(&test, &neighbours.owner, other_id).await;
            let guest = &neighbours.outsider;
            let own_id = create_workspace(&test, guest, &own_name).await;
            let before = read_state(&test);
            let mut statuses = Vec::new();
            for workspace_id in [own_id, guest.workspace_id, other_id] {
                let taken = Project {
                    workspace_id,
                    name: name.clone(),
                    ..project.clone()
                };
                statuses.push(save_project(&test, guest, &taken).await);
            }
            (statuses, before)
        });

        prop_assert_eq!(statuses, vec![StatusCode::FORBIDDEN; 3]);
        prop_assert_eq!(read_state(&test), before);
    }

    #[test]
    fn test_store_project_property_a_member_of_both_workspaces_moves_it(
        name in NAME_PATTERN,
    ) {
        let test = TestServer::start();
        let (saved, listed, moved) = block_on(async {
            let neighbours = start_neighbours(&test, OTHER_NAME).await;
            let owner = &neighbours.owner;
            let project =
                save_project_in(&test, owner, owner.workspace_id).await;
            let moved = Project {
                workspace_id: neighbours.other_workspace_id,
                name: name.clone(),
                ..project
            };
            let saved = save_project(&test, owner, &moved).await;
            let listed: Vec<Project> =
                test.get(&owner.owner, PROJECTS).await.json();
            (saved, listed, moved)
        });

        prop_assert_eq!(saved, StatusCode::OK);
        prop_assert_eq!(listed, vec![moved]);
    }
}
