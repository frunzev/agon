use agon_modules::projects::{PROJECTS, Project};
use agon_shared::ids::ProjectId;

use crate::support::server_properties::fixtures::{
    Account, create_account, create_project,
};
use crate::support::server_properties::test_client::TestServer;
use crate::support::stored_address_properties::old_stored_addresses::{
    OldAddress, list_addresses, list_stored_addresses,
    restart_with_stored_addresses,
};

pub struct RestartedProject {
    pub server: TestServer,
    pub account: Account,
    pub project_id: ProjectId,
}

pub async fn restart_project_with_old_addresses(
    test: &TestServer,
    old_addresses: &[OldAddress],
) -> RestartedProject {
    let account = create_account(test).await;
    let project = create_project(test, &account).await;
    let stored_addresses = list_stored_addresses(old_addresses);
    let server =
        restart_with_stored_addresses(test, project.id, &stored_addresses);
    RestartedProject {
        server,
        account,
        project_id: project.id,
    }
}

pub async fn list_first_project_addresses(
    server: &TestServer,
    account: &Account,
) -> Vec<String> {
    let projects: Vec<Project> =
        server.get(&account.owner, PROJECTS).await.json();
    list_addresses(&projects[0].repositories)
}
