use super::hosted_runner::{
    HostedRunner, join_and_approve, start_host_pairing,
    start_runner_beside_host,
};
use super::hosting_steps::{
    HostingDevice, read_hosted_address, start_hosting_device,
};
use super::server_backups::{pair_client_at, start_backup_ready_to_take_over};
use super::test_device::{RELAY_DISABLED, TestDevice, read_text};

const BACKUP_NAME: &str = "studio-mac";
const CLIENT_NAME: &str = "travel-laptop";

#[derive(Debug)]
pub struct HostWithBackup {
    pub hosting: HostingDevice,
    pub backup: TestDevice,
    pub workspace_id: String,
}

#[derive(Debug)]
pub struct RunnerGroup {
    pub nodes: HostedRunner,
    pub backup: TestDevice,
    pub client: TestDevice,
}

pub fn pair_backup_or_panic(
    start_backup: impl FnOnce() -> Result<TestDevice, String>,
) -> HostWithBackup {
    let Ok(hosting) = start_hosting_device() else {
        panic!("the device hosts the app server");
    };
    let workspace_id =
        read_text(&hosting.account, "/workspaces/0/id").unwrap_or_default();
    let address = read_hosted_address(&hosting.device).unwrap_or_default();
    let Ok(backup) = start_backup() else {
        panic!("the backup device starts");
    };
    let paired = pair_client_at(
        &hosting.device,
        &backup,
        &address,
        &workspace_id,
        BACKUP_NAME,
    );
    assert_eq!(paired, Ok(()));
    HostWithBackup {
        hosting,
        backup,
        workspace_id,
    }
}

pub fn pair_runner_group_or_panic() -> RunnerGroup {
    let Ok(nodes) = start_runner_beside_host(RELAY_DISABLED) else {
        panic!("the hosting device and the runner start");
    };
    let address =
        read_hosted_address(&nodes.hosting.device).unwrap_or_default();
    let Ok(backup) = start_backup_ready_to_take_over() else {
        panic!("the backup device starts");
    };
    let Ok(client) = TestDevice::start() else {
        panic!("the client device starts");
    };
    for (device, name) in [(&backup, BACKUP_NAME), (&client, CLIENT_NAME)] {
        let paired = pair_client_at(
            &nodes.hosting.device,
            device,
            &address,
            &nodes.workspace_id,
            name,
        );
        assert_eq!(paired, Ok(()));
    }
    let runner_paired = start_host_pairing(&nodes)
        .and_then(|session| join_and_approve(&nodes, &session, Some(address)));
    assert_eq!(runner_paired, Ok(()));
    RunnerGroup {
        nodes,
        backup,
        client,
    }
}
