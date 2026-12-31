#[cfg(feature = "runner")]
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock, RwLock};
#[cfg(feature = "server")]
use std::sync::{MutexGuard, PoisonError};
#[cfg(feature = "server")]
use std::time::Duration;

use agon_shared::encryption::DeviceIdentity;
#[cfg(feature = "server")]
use chrono::{DateTime, Utc};

use super::approver_pairings::ApproverPairings;
use super::data_folder_claim::DataFolderClaim;
use super::device_files::DeviceFiles;
use super::hosting_problem::{HostingProblem, describe_failed_start};
use super::identity_store::IdentityStore;
use super::machine_identity::find_machine_fingerprint;
use super::node_configuration::NodeConfiguration;
use super::node_error::NodeError;
use super::other_device_data::{is_data_of_another_device, set_aside_if_told};
#[cfg(feature = "server")]
use super::server_address::ServerAddress;
use crate::agents::{AgentCredentials, AgentPlace, ChosenOffers};
#[cfg(feature = "runner")]
use crate::agents::{AgentLoginDesk, KnownLogins, SubscriptionFolders};
#[cfg(feature = "server")]
use crate::devices::shared::HostedAppServer;
use crate::devices::shared::{
    DeviceSession, KeyProtection, PeerDialer, PeerSide, SecureHardware,
    ServerClient, TrustedDevices, connect_recorded_server,
    detect_secure_hardware, open_identity_store,
};
use crate::tasks::{NodeTerminals, RunnerState};
use crate::workspaces::WorkspaceKeyring;

pub type CachedIdentity = Option<Arc<DeviceIdentity>>;

#[derive(Debug)]
pub struct Node {
    pub(crate) identity_store: Arc<dyn IdentityStore>,
    pub(crate) key_protection: KeyProtection,
    pub(crate) agent_credentials: AgentCredentials,
    #[cfg(feature = "runner")]
    pub(crate) agent_login_desk: AgentLoginDesk,
    #[cfg(feature = "runner")]
    pub(crate) known_logins: KnownLogins,
    pub(crate) device_files: DeviceFiles,
    pub(crate) trusted_devices: Arc<TrustedDevices>,
    pub(crate) account_updates: tokio::sync::Mutex<()>,
    pub(crate) cached_identity: Mutex<CachedIdentity>,
    pub(crate) app_server: RwLock<Option<ServerClient>>,
    pub(crate) first_group_comparison: tokio::sync::OnceCell<()>,
    pub(crate) server_dialer: Arc<PeerDialer>,
    machine_fingerprint: Option<String>,
    approver_pairings: ApproverPairings,
    peer_side: OnceLock<Arc<PeerSide>>,
    pub(crate) runner_state: RunnerState,
    pub(crate) terminals: NodeTerminals,
    #[cfg(feature = "server")]
    app_server_port: u16,
    #[cfg(feature = "server")]
    takeover_after: Duration,
    #[cfg(feature = "server")]
    hosted_app_server: Mutex<Option<HostedAppServer>>,
    #[cfg(feature = "server")]
    backup_changes: tokio::sync::Mutex<()>,
    pub(crate) hosting_problem: Mutex<Option<HostingProblem>>,
    _data_folder_claim: DataFolderClaim,
}

impl Node {
    pub fn open(configuration: &NodeConfiguration) -> Result<Self, NodeError> {
        Self::open_on_hardware(configuration, detect_secure_hardware())
    }

    pub fn open_on_hardware(
        configuration: &NodeConfiguration,
        hardware: Option<Arc<dyn SecureHardware>>,
    ) -> Result<Self, NodeError> {
        let device_files = DeviceFiles::open(&configuration.data_directory)?;
        let data_folder_claim =
            DataFolderClaim::take(&configuration.data_directory)?;
        let opened_store = open_identity_store(
            &configuration.identity_store,
            &device_files,
            hardware.clone(),
        )?;
        let identity_store = opened_store.secrets;
        let runner_state = RunnerState::new(device_files.load_agent_offers()?);
        let is_from_another_device = is_data_of_another_device(
            &configuration.data_directory,
            identity_store.as_ref(),
        );
        if is_from_another_device {
            set_aside_if_told(configuration)?;
            return Self::open_on_hardware(configuration, hardware);
        }
        let agent_credentials =
            AgentCredentials::open(Arc::clone(&identity_store))?;
        let trusted_devices =
            TrustedDevices::kept_in(device_files.trusted_devices_path());
        let server_dialer = Arc::new(PeerDialer::default());
        let recorded_server = connect_recorded_server(
            &device_files,
            &trusted_devices,
            &server_dialer,
            None,
        );
        let (app_server, hosting_problem) = match recorded_server {
            Ok(app_server) => (app_server, None),
            Err(problem) => (None, Some(describe_failed_start(&problem))),
        };
        Ok(Self {
            identity_store,
            key_protection: opened_store.key_protection,
            agent_credentials,
            #[cfg(feature = "runner")]
            agent_login_desk: AgentLoginDesk::default(),
            #[cfg(feature = "runner")]
            known_logins: KnownLogins::of_subscriptions(
                SubscriptionFolders::kept_in(
                    configuration.data_directory.clone(),
                ),
            ),
            device_files,
            trusted_devices: Arc::new(trusted_devices),
            account_updates: tokio::sync::Mutex::new(()),
            cached_identity: Mutex::new(None),
            app_server: RwLock::new(app_server),
            first_group_comparison: tokio::sync::OnceCell::new(),
            server_dialer,
            machine_fingerprint: find_machine_fingerprint(
                &configuration.machine_identity,
            ),
            approver_pairings: ApproverPairings::default(),
            peer_side: OnceLock::new(),
            runner_state,
            terminals: NodeTerminals::default(),
            #[cfg(feature = "server")]
            app_server_port: configuration.app_server_port,
            #[cfg(feature = "server")]
            takeover_after: Duration::from_secs(
                configuration.server_takeover_seconds,
            ),
            #[cfg(feature = "server")]
            hosted_app_server: Mutex::new(None),
            #[cfg(feature = "server")]
            backup_changes: tokio::sync::Mutex::new(()),
            hosting_problem: Mutex::new(hosting_problem),
            _data_folder_claim: data_folder_claim,
        })
    }

    #[must_use]
    pub fn device_files(&self) -> &DeviceFiles {
        &self.device_files
    }

    #[cfg(feature = "runner")]
    pub(crate) fn data_directory(&self) -> &Path {
        &self.device_files.data_directory
    }

    pub fn forget_device_records(&self) -> Result<(), NodeError> {
        self.identity_store.forget_peer_secret()?;
        self.device_files.remove_device_records()?;
        *self.write_app_server() = None;
        self.forget_hosting_problem();
        Ok(())
    }

    #[cfg(feature = "server")]
    pub(crate) fn shared_trusted_devices(&self) -> Arc<TrustedDevices> {
        Arc::clone(&self.trusted_devices)
    }

    pub(crate) fn trusted_devices(&self) -> &TrustedDevices {
        &self.trusted_devices
    }

    pub(crate) fn machine_fingerprint(&self) -> Option<String> {
        self.machine_fingerprint.clone()
    }

    pub(crate) fn approver_pairings(&self) -> &ApproverPairings {
        &self.approver_pairings
    }

    pub fn open_session(&self) -> Result<DeviceSession, NodeError> {
        let identity = self.find_identity()?.ok_or(NodeError::NoAccount)?;
        let account = self
            .device_files
            .load_account()?
            .ok_or(NodeError::NoAccount)?;
        let keyring = WorkspaceKeyring::open_sealed_keys(
            &identity,
            &account.sealed_workspace_keys,
        )?;
        Ok(DeviceSession {
            identity,
            account,
            keyring,
            trusted_devices: Arc::clone(&self.trusted_devices),
            server: self.app_server()?,
        })
    }

    pub fn attach_peer_side(&self, peer_side: Arc<PeerSide>) {
        let _already_attached = self.peer_side.set(peer_side);
    }

    pub(crate) fn peer_side(&self) -> Result<&PeerSide, NodeError> {
        self.peer_side
            .get()
            .map(AsRef::as_ref)
            .ok_or(NodeError::NoPeerEndpoint)
    }

    #[must_use]
    pub fn runner_state(&self) -> &RunnerState {
        &self.runner_state
    }

    pub fn choose_agent_offers(
        &self,
        offers: &[AgentPlace],
        accepts_danger: bool,
    ) -> Result<(), NodeError> {
        if self.runner_state.settings_in_effect().is_none() {
            return Err(NodeError::RunnerUnavailable);
        }
        if offers.is_empty() {
            return Err(NodeError::NoAgentOffers);
        }
        let chosen_offers = ChosenOffers::choose(offers, accepts_danger)
            .ok_or(NodeError::SandboxStaysOn)?;
        self.device_files.save_agent_offers(&chosen_offers)?;
        self.runner_state
            .remember_chosen_offers(chosen_offers.places().to_vec());
        Ok(())
    }

    #[cfg(feature = "server")]
    pub(crate) fn app_server_port(&self) -> u16 {
        self.app_server_port
    }

    #[cfg(feature = "server")]
    pub(crate) fn takeover_after(&self) -> Duration {
        self.takeover_after
    }

    #[cfg(feature = "server")]
    pub(crate) fn hosted_server_address(&self) -> Option<ServerAddress> {
        let hosted_slot = self.lock_hosted_app_server();
        hosted_slot.as_ref().map(HostedAppServer::public_address)
    }

    #[cfg(feature = "server")]
    pub(crate) fn find_waiting_copy(&self) -> Option<DateTime<Utc>> {
        let hosted_slot = self.lock_hosted_app_server();
        hosted_slot
            .as_ref()?
            .takeover_asking()
            .read()
            .copy_saved_at()
    }

    #[cfg(feature = "server")]
    pub(crate) async fn lock_backup_changes(
        &self,
    ) -> tokio::sync::MutexGuard<'_, ()> {
        self.backup_changes.lock().await
    }

    #[cfg(feature = "server")]
    pub(crate) fn lock_hosted_app_server(
        &self,
    ) -> MutexGuard<'_, Option<HostedAppServer>> {
        self.hosted_app_server
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
