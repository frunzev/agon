use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use agon_modules::devices::ServerGroupView;
use serde_json::{Value, json};

use crate::support::free_port::pick_free_port;
use crate::support::hosting_properties::hosting_desk::read_own_group;
use crate::support::hosting_steps::{
    HostingDevice, read_hosted_address, start_hosting_device,
};
use crate::support::json_text::read_text;
use crate::support::server_backups::{
    TAKEOVER_SECONDS, create_project, pair_client_at, read_hosted_state,
    start_server_backup, wait_until_copied, wait_until_standing,
};
use crate::support::test_device::{StoppedDevice, TestDevice};

pub const STEADY_TAKEOVER_SECONDS: u64 = 3600;
pub const READY_TAKEOVER_SECONDS: u64 = TAKEOVER_SECONDS;
pub const TAKEOVER_LIMIT: Duration = Duration::from_secs(60);
const BACKUP_NAME: &str = "studio-mac";
const PROJECT_PREFIX: &str = "kept-project";
const MISSING_REVISION: &str = "the saved state has no revision";

static SHARED_GROUP: OnceLock<Result<BackupGroup, String>> = OnceLock::new();
static WRITTEN_PROJECTS: AtomicUsize = AtomicUsize::new(0);

#[derive(Debug)]
pub struct BackupGroup {
    pub hosting: HostingDevice,
    pub backup: TestDevice,
    pub backup_port: u16,
    pub workspace_id: String,
    pub started: Value,
}

#[derive(Debug)]
pub struct PairedDevice {
    pub hosting: HostingDevice,
    pub device: TestDevice,
    pub port: u16,
    pub workspace_id: String,
}

fn pair_with_host(
    hosting: &TestDevice,
    joining: &TestDevice,
    workspace_id: &str,
    device_name: &str,
) -> Result<(), String> {
    let address = read_hosted_address(hosting)?;
    pair_client_at(hosting, joining, &address, workspace_id, device_name)
}

pub fn pair_a_keeping_device(
    takeover_seconds: u64,
) -> Result<PairedDevice, String> {
    let hosting = start_hosting_device()?;
    let workspace_id = read_text(&hosting.account, "/workspaces/0/id")?;
    let port = pick_free_port()?;
    let device = TestDevice::start_keeping(port, takeover_seconds)?;
    pair_with_host(&hosting.device, &device, &workspace_id, BACKUP_NAME)?;
    Ok(PairedDevice {
        hosting,
        device,
        port,
        workspace_id,
    })
}

pub fn start_backup_group(
    takeover_seconds: u64,
) -> Result<BackupGroup, String> {
    let paired = pair_a_keeping_device(takeover_seconds)?;
    let started = start_server_backup(&paired.device)?;
    Ok(BackupGroup {
        hosting: paired.hosting,
        backup: paired.device,
        backup_port: paired.port,
        workspace_id: paired.workspace_id,
        started,
    })
}

pub fn shared_backup_group() -> Result<&'static BackupGroup, String> {
    let group = SHARED_GROUP
        .get_or_init(|| start_backup_group(STEADY_TAKEOVER_SECONDS));
    group.as_ref().map_err(Clone::clone)
}

impl BackupGroup {
    pub fn read_active_group(&self) -> Result<ServerGroupView, String> {
        read_own_group(&self.hosting.device, self.hosting.port)
    }

    pub fn read_backup_group(&self) -> Result<ServerGroupView, String> {
        read_own_group(&self.backup, self.backup_port)
    }

    pub fn pair_another_device(
        &self,
        device_name: &str,
    ) -> Result<TestDevice, String> {
        let port = pick_free_port()?;
        let device = TestDevice::start_keeping(port, READY_TAKEOVER_SECONDS)?;
        let hosting = &self.hosting.device;
        pair_with_host(hosting, &device, &self.workspace_id, device_name)?;
        Ok(device)
    }

    pub fn write_and_wait_for_copy(&self) -> Result<Value, String> {
        let number = WRITTEN_PROJECTS.fetch_add(1, Ordering::SeqCst);
        let name = format!("{PROJECT_PREFIX}-{number}");
        create_project(&self.hosting.device, &self.workspace_id, &name)?;
        wait_until_copied(&self.hosting.device, &self.backup)
    }

    pub fn restart_the_backup(self) -> Result<Self, String> {
        let backup = self.backup.stop_and_start_again()?;
        Ok(Self { backup, ..self })
    }

    pub fn stop_active_and_wait_for_takeover(
        self,
    ) -> Result<TakenOverGroup, String> {
        let Self {
            hosting,
            backup,
            backup_port,
            ..
        } = self;
        let stopped = hosting.device.stop();
        wait_until_standing(&backup, "active", TAKEOVER_LIMIT)?;
        Ok(TakenOverGroup {
            former_host: stopped,
            backup,
            backup_port,
        })
    }
}

#[derive(Debug)]
pub struct TakenOverGroup {
    pub former_host: StoppedDevice,
    pub backup: TestDevice,
    pub backup_port: u16,
}

pub fn start_and_take_over() -> Result<TakenOverGroup, String> {
    let group = start_backup_group(READY_TAKEOVER_SECONDS)?;
    group.stop_active_and_wait_for_takeover()
}

pub fn revoke_device(
    hosting: &TestDevice,
    device_id: &str,
) -> Result<(), String> {
    hosting.run(&json!({
        "command": "revoke_device",
        "device_id": device_id,
    }))?;
    Ok(())
}

pub fn read_state_revision(device: &TestDevice) -> Result<u64, String> {
    let state = read_hosted_state(device)?;
    let revision = state["revision"].as_u64();
    revision.ok_or_else(|| MISSING_REVISION.to_owned())
}
