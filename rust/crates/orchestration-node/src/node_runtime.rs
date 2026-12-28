use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use orchestration_p2p::network_watch::get_if_addrs;
use tokio::runtime::{Handle, Runtime};
use tokio::time::timeout;

#[cfg(feature = "runner")]
use crate::agent_login::settle_left_logins;
#[cfg(feature = "app-server")]
use crate::app_server_hosting::{
    restart_recorded_app_server, stop_hosted_app_server,
};
use crate::command_reply::render_error_reply;
#[cfg(feature = "runner")]
use crate::command_reply::render_node_error_reply;
use crate::commands::dispatch_command;
use crate::identity_store::{SecureHardware, detect_secure_hardware};
use crate::link_network::{
    keep_watching_networks, read_network_reach, reopen_front_door,
};
use crate::node::Node;
use crate::node_configuration::NodeConfiguration;
use crate::node_error::NodeError;
use crate::peer_side::{
    PeerSide, ReachChoice, keep_devices_known, start_announcer,
};
#[cfg(feature = "runner")]
use crate::runner_bridge::RunnerLauncher;
#[cfg(not(feature = "runner"))]
use crate::runner_settings::RunnerChoice;

const ENDPOINT_CLOSE_LIMIT: Duration = Duration::from_secs(3);
const LEFT_WORK_LIMIT: Duration = Duration::from_secs(3);
const STOPPED_PROBLEM: &str = "the node has stopped";

#[derive(Debug)]
pub struct NodeRuntime {
    handle: Handle,
    running_runtime: Mutex<Option<Runtime>>,
    node: Arc<Node>,
    peer_side: Arc<PeerSide>,
    #[cfg(feature = "runner")]
    runner_launcher: RunnerLauncher,
}

impl NodeRuntime {
    pub fn start(configuration_json: &str) -> Result<Self, NodeError> {
        let configuration = NodeConfiguration::from_json(configuration_json)?;
        Self::start_configured(&configuration)
    }

    pub fn start_configured(
        configuration: &NodeConfiguration,
    ) -> Result<Self, NodeError> {
        Self::start_on_hardware(configuration, detect_secure_hardware())
    }

    pub fn start_on_hardware(
        configuration: &NodeConfiguration,
        hardware: Option<Arc<dyn SecureHardware>>,
    ) -> Result<Self, NodeError> {
        #[cfg(not(feature = "runner"))]
        if matches!(configuration.runner, Some(RunnerChoice::Given(_))) {
            return Err(NodeError::RunnerUnavailable);
        }
        #[cfg(feature = "runner")]
        let runner_launcher = RunnerLauncher::prepare(configuration)?;
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(NodeError::RuntimeNotStarted)?;
        let node = Arc::new(Node::open_on_hardware(configuration, hardware)?);
        #[cfg(feature = "runner")]
        runtime.block_on(settle_left_logins(
            node.known_logins().subscription_folders(),
        ));
        let _entered_runtime = runtime.enter();
        let link_network = configuration.link_network;
        let reach_path = node.device_files().network_reach_path();
        let chosen_reach = read_network_reach(&reach_path);
        let front_door = reopen_front_door(
            link_network,
            &node.device_files().link_port_path(),
            chosen_reach,
        )?;
        let reach_choice = ReachChoice::new(
            &front_door,
            link_network,
            &reach_path,
            chosen_reach,
        );
        let peer_side =
            PeerSide::open(front_door.clone(), reach_choice, &node)?;
        let peer_side = Arc::new(peer_side);
        node.attach_peer_side(Arc::clone(&peer_side));
        #[cfg(feature = "app-server")]
        restart_off_the_calling_thread(&runtime, &node)?;
        #[cfg(not(feature = "app-server"))]
        if node.device_files().load_hosted_server()?.is_some() {
            return Err(NodeError::HostingUnavailable);
        }
        runtime.spawn(keep_watching_networks(
            front_door,
            link_network,
            get_if_addrs,
        ));
        runtime.spawn(keep_devices_known(
            Arc::clone(&node),
            Arc::clone(&peer_side),
        ));
        start_announcer(&runtime, Arc::clone(&node), Arc::clone(&peer_side));

        #[cfg(feature = "runner")]
        runner_launcher.start_when_ready(runtime.handle(), &node)?;
        Ok(Self {
            handle: runtime.handle().clone(),
            running_runtime: Mutex::new(Some(runtime)),
            node,
            peer_side,
            #[cfg(feature = "runner")]
            runner_launcher,
        })
    }

    #[must_use]
    pub fn handle_command(&self, command_json: &str) -> String {
        let node = Arc::clone(&self.node);
        let command_text = command_json.to_owned();
        let dispatching = self.handle.spawn(async move {
            dispatch_command(&node, &command_text).await
        });
        let reply = match self.handle.block_on(dispatching) {
            Ok(reply) => reply,
            Err(problem) if problem.is_cancelled() => {
                return render_error_reply(STOPPED_PROBLEM);
            }
            Err(problem) => render_error_reply(&problem.to_string()),
        };
        #[cfg(feature = "runner")]
        if let Err(problem) = self
            .runner_launcher
            .start_when_ready(&self.handle, &self.node)
        {
            return render_node_error_reply(&problem);
        }
        reply
    }

    pub fn stop(&self) {
        let mut running_runtime = self
            .running_runtime
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let Some(runtime) = running_runtime.take() else {
            return;
        };

        #[cfg(feature = "runner")]
        self.runner_launcher.stop(&self.handle);
        let link_point = self.peer_side.link_point();
        let node = Arc::clone(&self.node);
        let closing = async move {
            #[cfg(feature = "app-server")]
            stop_hosted_app_server(&node).await;
            link_point.close().await;
        };
        let bounded_closing =
            async move { timeout(ENDPOINT_CLOSE_LIMIT, closing).await };
        let _endpoints_closed = runtime.block_on(bounded_closing);
        runtime.shutdown_timeout(LEFT_WORK_LIMIT);
        #[cfg(feature = "runner")]
        self.runner_launcher.remove_left_containers();
    }
}

impl Drop for NodeRuntime {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(feature = "app-server")]
fn restart_off_the_calling_thread(
    runtime: &Runtime,
    node: &Arc<Node>,
) -> Result<(), NodeError> {
    let restarting_node = Arc::clone(node);
    let restarting = runtime.spawn(async move {
        restart_recorded_app_server(&restarting_node).await
    });
    let restarted = runtime.block_on(restarting)?;
    if let Err(problem) = restarted {
        node.record_hosting_problem(problem);
    }
    Ok(())
}
