use std::collections::BTreeMap;
use std::mem;
use std::sync::Arc;

use iroh::Endpoint;
use iroh::endpoint::Connection;
use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_server::SystemClock;
use tokio::runtime::{Builder, Handle, Runtime};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::task::JoinHandle;

use crate::fleet::{CLIENT_DEVICE_NAME, Fleet, WORKSPACE_NAME};
use crate::fleet_text::describe;
use crate::link_endpoints::connect_within_limit;
use crate::link_hop::LinkHop;
use crate::paired_machines::PairedMachine;
use crate::trust_world::TrustState;

pub type RawAcceptance = JoinHandle<Result<(Endpoint, Connection), String>>;

#[derive(Debug)]
pub enum ConnectionOutcome {
    Linked(RunnerLink),
    Refused(String),
}

#[derive(Debug, Default)]
pub struct LinkResources {
    pub endpoints: BTreeMap<String, PeerEndpoint>,
    pub known_addresses: BTreeMap<String, PeerAddress>,
    pub raw_acceptance: Option<RawAcceptance>,
    pub link: Option<PeerLink>,
    pub received_frames: Option<UnboundedReceiver<Vec<u8>>>,
    pub hop: Option<LinkHop>,
    pub attacker_watch: Option<JoinHandle<bool>>,
    pub paired: BTreeMap<String, PairedMachine>,
}

impl LinkResources {
    pub async fn dial(
        &mut self,
        dialer_name: &str,
        dialer: PeerEndpoint,
        answerer_address: &PeerAddress,
    ) -> Result<ConnectionOutcome, String> {
        let connected = connect_within_limit(&dialer, answerer_address).await;
        self.endpoints.insert(dialer_name.to_owned(), dialer);
        let link = connected?;
        let link_kind = link.sender.link_kind();
        self.link = Some(link);
        Ok(ConnectionOutcome::Linked(link_kind))
    }
}

#[derive(Debug, Default)]
pub struct LinkWorld {
    pub networks: BTreeMap<String, String>,
    pub client_name: Option<String>,
    pub runner_name: Option<String>,
    pub known_keys: BTreeMap<String, [u8; 32]>,
    pub is_direct_link_blocked: bool,
    pub outcome: Option<ConnectionOutcome>,
    pub workspace_name: Option<String>,
    pub trust: TrustState,
    pub resources: LinkResources,
    fleet: Option<Fleet>,
    runtime: Option<Runtime>,
}

impl LinkWorld {
    pub fn runtime_handle(&mut self) -> Result<Handle, String> {
        if self.runtime.is_none() {
            let built = Builder::new_multi_thread()
                .enable_all()
                .build()
                .map_err(describe)?;
            self.runtime = Some(built);
        }
        let runtime = self.runtime.as_ref();
        let runtime = runtime.ok_or("the link runtime is missing")?;
        Ok(runtime.handle().clone())
    }

    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        if self.fleet.is_none() {
            let named_client = self.client_name.as_deref();
            let client_name = named_client.unwrap_or(CLIENT_DEVICE_NAME);
            let workspace_name = self.workspace_name();
            let fleet = Fleet::start_with(
                client_name,
                &workspace_name,
                Arc::new(SystemClock),
            )?;
            self.fleet = Some(fleet);
        }
        self.fleet
            .as_mut()
            .ok_or_else(|| "the fleet is missing".into())
    }

    pub fn workspace_name(&self) -> String {
        let named = self.workspace_name.as_deref();
        named.unwrap_or(WORKSPACE_NAME).to_owned()
    }

    pub fn paired(
        &self,
        machine_name: &str,
    ) -> Result<&PairedMachine, String> {
        let paired = &self.resources.paired;
        paired
            .get(machine_name)
            .ok_or_else(|| format!("{machine_name} is not paired"))
    }

    pub fn place(&mut self, machine_name: String, network_name: String) {
        self.networks.insert(machine_name, network_name);
    }

    pub fn linked_pair(&self) -> Result<(String, String), String> {
        let client_name = self.client_name.clone().ok_or("no client")?;
        let runner_name = self.runner_name.clone().ok_or("no runner")?;
        Ok((client_name, runner_name))
    }

    pub fn share_network(&self, first: &str, second: &str) -> bool {
        let first_network = self.networks.get(first);
        first_network.is_some() && first_network == self.networks.get(second)
    }

    pub fn endpoint(
        &self,
        machine_name: &str,
    ) -> Result<&PeerEndpoint, String> {
        let endpoints = &self.resources.endpoints;
        endpoints
            .get(machine_name)
            .ok_or_else(|| format!("{machine_name} has no endpoint"))
    }

    pub fn known_address(
        &self,
        machine_name: &str,
    ) -> Result<PeerAddress, String> {
        let addresses = &self.resources.known_addresses;
        let address = addresses.get(machine_name).cloned();
        address
            .ok_or_else(|| format!("the address of {machine_name} is unknown"))
    }
}

impl Drop for LinkWorld {
    fn drop(&mut self) {
        let resources = mem::take(&mut self.resources);
        if let Some(runtime) = &self.runtime {
            let _entered = runtime.enter();
            drop(resources);
        }
    }
}
