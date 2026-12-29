mod account_updates;
mod agent_login_access;
mod app_server_access;
mod current_keys;
mod device_session;
mod earlier_account;
mod earlier_names;
mod hosting_problem_access;
mod identity_access;
mod terminal_access;

use std::sync::{Arc, Mutex, OnceLock, RwLock};
#[cfg(feature = "app-server")]
use std::sync::{MutexGuard, PoisonError};
#[cfg(feature = "app-server")]
use std::time::Duration;

use agon_modules::workspaces::WorkspaceKeyring;
use agon_shared::encryption::DeviceIdentity;
#[cfg(feature = "app-server")]
use chrono::{DateTime, Utc};
use orchestration_core::agent_place::AgentPlace;

use crate::agent_credentials::AgentCredentials;
#[cfg(feature = "runner")]
use crate::agent_login::{AgentLoginDesk, KnownLogins, SubscriptionFolders};
#[cfg(feature = "app-server")]
use crate::app_server_hosting::HostedAppServer;
use crate::approver_pairings::ApproverPairings;
use crate::data_folder_claim::DataFolderClaim;
use crate::device_files::DeviceFiles;
use crate::device_trust::TrustedDevices;
use crate::hosting_problem::{HostingProblem, describe_failed_start};
use crate::identity_store::{
    IdentityStore, KeyProtection, SecureHardware, detect_secure_hardware,
    open_identity_store,
};
use crate::machine_identity::find_machine_fingerprint;
use crate::node_configuration::NodeConfiguration;
use crate::node_error::NodeError;
use crate::other_device_data::{is_data_of_another_device, set_aside_if_told};
use crate::peer_side::PeerSide;
use crate::place_offers::normalize_offers;
use crate::runner_state::RunnerState;
#[cfg(feature = "app-server")]
use crate::server_address::ServerAddress;
use crate::server_client::{PeerDialer, ServerClient};
use crate::terminals::NodeTerminals;
use app_server_access::connect_recorded_server;
pub use device_session::DeviceSession;

type CachedIdentity = Option<Arc<DeviceIdentity>>;

#[derive(Debug)]
pub struct Node {
    identity_store: Arc<dyn IdentityStore>,
    key_protection: KeyProtection,
    agent_credentials: Arc<AgentCredentials>,
    #[cfg(feature = "runner")]
    agent_login_desk: AgentLoginDesk,
    #[cfg(feature = "runner")]
    known_logins: KnownLogins,
    device_files: DeviceFiles,
    trusted_devices: Arc<TrustedDevices>,
    account_updates: tokio::sync::Mutex<()>,
    cached_identity: Mutex<CachedIdentity>,
    app_server: RwLock<Option<ServerClient>>,
    server_dialer: Arc<PeerDialer>,
    machine_fingerprint: Option<String>,
    approver_pairings: ApproverPairings,
    peer_side: OnceLock<Arc<PeerSide>>,
    runner_state: RunnerState,
    terminals: NodeTerminals,
    #[cfg(feature = "app-server")]
    app_server_port: u16,
    #[cfg(feature = "app-server")]
    takeover_after: Duration,
    #[cfg(feature = "app-server")]
    hosted_app_server: Mutex<Option<HostedAppServer>>,
    #[cfg(feature = "app-server")]
    backup_changes: tokio::sync::Mutex<()>,
    hosting_problem: Mutex<Option<HostingProblem>>,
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
            Arc::new(AgentCredentials::open(Arc::clone(&identity_store))?);
        let trusted_devices =
            TrustedDevices::kept_in(device_files.trusted_devices_path());
        let server_dialer = Arc::new(PeerDialer::default());
        let recorded_server =
            connect_recorded_server(&device_files, &server_dialer, None);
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
            server_dialer,
            machine_fingerprint: find_machine_fingerprint(
                &configuration.machine_identity,
            ),
            approver_pairings: ApproverPairings::default(),
            peer_side: OnceLock::new(),
            runner_state,
            terminals: NodeTerminals::default(),
            #[cfg(feature = "app-server")]
            app_server_port: configuration.app_server_port,
            #[cfg(feature = "app-server")]
            takeover_after: Duration::from_secs(
                configuration.server_takeover_seconds,
            ),
            #[cfg(feature = "app-server")]
            hosted_app_server: Mutex::new(None),
            #[cfg(feature = "app-server")]
            backup_changes: tokio::sync::Mutex::new(()),
            hosting_problem: Mutex::new(hosting_problem),
            _data_folder_claim: data_folder_claim,
        })
    }

    #[must_use]
    pub fn device_files(&self) -> &DeviceFiles {
        &self.device_files
    }

    pub fn forget_device_records(&self) -> Result<(), NodeError> {
        self.identity_store.forget_peer_secret()?;
        self.device_files.remove_device_records()?;
        *self.write_app_server() = None;
        self.forget_hosting_problem();
        Ok(())
    }

    pub(crate) fn server_dialer(&self) -> &PeerDialer {
        &self.server_dialer
    }

    #[cfg(feature = "app-server")]
    pub(crate) fn shared_server_dialer(&self) -> Arc<PeerDialer> {
        Arc::clone(&self.server_dialer)
    }

    #[cfg(feature = "app-server")]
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

    pub(crate) fn attach_peer_side(&self, peer_side: Arc<PeerSide>) {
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
    ) -> Result<(), NodeError> {
        if self.runner_state.settings_in_effect().is_none() {
            return Err(NodeError::RunnerUnavailable);
        }
        if offers.is_empty() {
            return Err(NodeError::NoAgentOffers);
        }
        let normalized_offers = normalize_offers(offers);
        self.device_files.save_agent_offers(&normalized_offers)?;
        self.runner_state.remember_chosen_offers(normalized_offers);
        Ok(())
    }

    #[cfg(feature = "app-server")]
    pub(crate) fn app_server_port(&self) -> u16 {
        self.app_server_port
    }

    #[cfg(feature = "app-server")]
    pub(crate) fn takeover_after(&self) -> Duration {
        self.takeover_after
    }

    #[cfg(feature = "app-server")]
    pub(crate) fn hosted_server_address(&self) -> Option<ServerAddress> {
        let hosted_slot = self.lock_hosted_app_server();
        hosted_slot.as_ref().map(HostedAppServer::public_address)
    }

    #[cfg(feature = "app-server")]
    pub(crate) fn find_waiting_copy(&self) -> Option<DateTime<Utc>> {
        let hosted_slot = self.lock_hosted_app_server();
        hosted_slot
            .as_ref()?
            .takeover_asking()
            .read()
            .copy_saved_at()
    }

    #[cfg(feature = "app-server")]
    pub(crate) async fn lock_backup_changes(
        &self,
    ) -> tokio::sync::MutexGuard<'_, ()> {
        self.backup_changes.lock().await
    }

    #[cfg(feature = "app-server")]
    pub(crate) fn lock_hosted_app_server(
        &self,
    ) -> MutexGuard<'_, Option<HostedAppServer>> {
        self.hosted_app_server
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
