use crate::support::hosting_steps::{
    HostingDevice, read_hosted_address, start_hosting_device,
};
use crate::support::json_text::read_text;
use crate::support::server_backups::pair_client_at;
use crate::support::test_device::TestDevice;

const BACKUP_NAME: &str = "studio-mac";

#[derive(Debug)]
pub struct HostWithBackup {
    pub hosting: HostingDevice,
    pub backup: TestDevice,
    pub workspace_id: String,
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
