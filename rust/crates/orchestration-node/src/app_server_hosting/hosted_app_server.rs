use std::future::pending;
use std::net::TcpListener as StandardTcpListener;
use std::path::Path;
use std::sync::Arc;

use chrono::Utc;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::leader_watch::LeaderWatch;
use orchestration_security::request_signing::RequestReceiver;
use orchestration_server::{
    EVENTS_LONG_POLL_TIMEOUT, STANDARD_SERVER_TIMINGS, Server, ServerError,
    ServerSettings, SharedServer, SystemClock, build_router, serve_app_server,
};
use tokio::net::TcpListener;
use tokio::task::JoinSet;

use super::HostedServerAccess;
use super::group_keeping::TakeoverAsking;
use super::hosted_endpoint::HostedEndpoint;
use super::hosting_logging::{WRITE_STOPPING_FAILURE, log_failure};
use super::known_callers::keep_callers_known;
use super::peer_serving::serve_over_peer_link;
use crate::local_network::ServerAnnouncement;
use crate::node_error::NodeError;
use crate::server_address::ServerAddress;
use crate::server_order::OwnServerRoute;

const LOOPBACK_ADDRESS_PREFIX: &str = "http://127.0.0.1:";

#[derive(Debug)]
pub(crate) struct HostedAppServer {
    _announcement: ServerAnnouncement,
    server: SharedServer,
    endpoint: Arc<HostedEndpoint>,
    takeover_asking: Arc<TakeoverAsking>,
    leader_watch: LeaderWatch,
    tasks: JoinSet<()>,
    local_address: String,
    is_keeping: bool,
}

impl HostedAppServer {
    pub(super) fn start(
        listener: StandardTcpListener,
        endpoint: HostedEndpoint,
        data_directory: &Path,
    ) -> Result<Self, NodeError> {
        let public_address = ServerAddress::Peer(endpoint.address());
        let settings = ServerSettings {
            data_directory: data_directory.to_path_buf(),
            public_address: public_address.to_string(),
            long_poll_timeout: EVENTS_LONG_POLL_TIMEOUT,
            timings: STANDARD_SERVER_TIMINGS,
        };
        let server = Server::open(settings, Arc::new(SystemClock))
            .map_err(describe_opening_problem)?;
        let server = Arc::new(server);
        let local_port = listener
            .local_addr()
            .map_err(NodeError::HostedListenerFailed)?
            .port();
        let listener = TcpListener::from_std(listener)
            .map_err(NodeError::HostedListenerFailed)?;
        let server_id = server.device_id().0;
        let announcing = ServerAnnouncement::start(
            &server_id,
            &public_address,
            endpoint.front_door(),
        );
        let announcement = announcing?;

        let endpoint = Arc::new(endpoint);
        let own_key = endpoint.address().endpoint_public_key;
        let router = build_router(
            Arc::clone(&server),
            RequestReceiver::PeerServer(own_key),
        );
        let mut tasks = JoinSet::new();
        let loopback_serving =
            serve_app_server(listener, Arc::clone(&server), pending());
        tasks.spawn(loopback_serving);
        tasks.spawn(serve_over_peer_link(Arc::clone(&endpoint), router));
        tasks.spawn(keep_callers_known(
            Arc::clone(&server),
            Arc::clone(&endpoint),
        ));
        Ok(Self {
            _announcement: announcement,
            server,
            endpoint,
            takeover_asking: Arc::default(),
            leader_watch: LeaderWatch::begin(Utc::now()),
            tasks,
            local_address: format!("{LOOPBACK_ADDRESS_PREFIX}{local_port}"),
            is_keeping: false,
        })
    }

    pub(crate) fn server(&self) -> SharedServer {
        Arc::clone(&self.server)
    }

    pub(crate) fn endpoint(&self) -> Arc<HostedEndpoint> {
        Arc::clone(&self.endpoint)
    }

    pub(crate) fn takeover_asking(&self) -> Arc<TakeoverAsking> {
        Arc::clone(&self.takeover_asking)
    }

    pub(super) fn leader_watch(&self) -> LeaderWatch {
        self.leader_watch.clone()
    }

    pub(super) fn reach_leader(&mut self, leader_id: &DeviceId) {
        self.leader_watch.reach(leader_id, Utc::now());
    }

    pub(crate) fn own_route(&self) -> OwnServerRoute {
        OwnServerRoute {
            endpoint_public_key: self.endpoint.address().endpoint_public_key,
            local_address: ServerAddress::Web(self.local_address.clone()),
        }
    }

    pub(super) fn is_keeping(&self) -> bool {
        self.is_keeping
    }

    pub(super) fn start_keeping(
        &mut self,
        keeping: impl Future<Output = ()> + Send + 'static,
    ) {
        self.tasks.spawn(keeping);
        self.is_keeping = true;
    }

    pub(super) fn describe_access(
        &self,
    ) -> Result<HostedServerAccess, NodeError> {
        let setup_code = self.server.read_setup_code()?;
        Ok(HostedServerAccess {
            local_address: self.local_address.clone(),
            setup_code,
        })
    }

    pub(crate) fn public_address(&self) -> ServerAddress {
        ServerAddress::Peer(self.endpoint.address())
    }

    pub(super) async fn stop(mut self) {
        self.endpoint.close().await;
        self.tasks.shutdown().await;
        self.takeover_asking.withdraw();
        log_failure(WRITE_STOPPING_FAILURE, self.server.step_down());
    }
}

fn describe_opening_problem(problem: ServerError) -> NodeError {
    if matches!(problem, ServerError::DamagedSavedData(_)) {
        return NodeError::HostedServerDamaged(problem.to_string());
    }
    NodeError::from(problem)
}
