mod hosted_app_server;
mod hosted_endpoint;
mod hosted_listener;
mod peer_serving;

use std::fs;
use std::io::ErrorKind;

use agon_shared::files::remove_file_if_present;

use super::device_files::HostedServerRecord;
use super::hosting_problem::{HostingProblem, describe_failed_start};
use super::node::Node;
use super::node_error::NodeError;
use crate::devices::keep_server_group;

pub use hosted_app_server::HostedAppServer;
pub use hosted_endpoint::HostedEndpoint;
pub use hosted_listener::bind_hosted_listener;

#[derive(Debug)]
pub struct HostedServerAccess {
    pub(crate) local_address: String,
    pub(crate) setup_code: Option<String>,
}

pub async fn host_app_server(
    node: &Node,
) -> Result<HostedServerAccess, NodeError> {
    if let Some(hosted) = node.lock_hosted_app_server().as_ref() {
        return hosted.describe_access();
    }

    let record = HostedServerRecord {
        port: node.app_server_port(),
    };
    let hosted = start_hosted_server(node, &record)?;
    node.device_files().save_hosted_server(&record)?;

    let access = hosted.describe_access();
    *node.lock_hosted_app_server() = Some(hosted);
    access
}

pub async fn restart_recorded_app_server(
    node: &Node,
) -> Result<(), HostingProblem> {
    let loaded_record = node
        .device_files()
        .load_hosted_server()
        .map_err(|problem| describe_failed_start(&problem))?;
    let Some(record) = loaded_record else {
        return Ok(());
    };
    let hosted = start_hosted_server(node, &record)
        .map_err(|problem| describe_failed_start(&problem))?;
    *node.lock_hosted_app_server() = Some(hosted);
    keep_server_group(node).map_err(|problem| describe_failed_start(&problem))
}

pub async fn stop_hosted_app_server(node: &Node) {
    let stopped_server = node.lock_hosted_app_server().take();
    if let Some(hosted) = stopped_server {
        hosted.stop().await;
    }
}

pub async fn forget_hosted_app_server(node: &Node) -> Result<(), NodeError> {
    stop_hosted_app_server(node).await;
    let record_path = node.device_files().hosted_server_record_path();
    remove_file_if_present(&record_path)
        .map_err(|problem| describe_not_removed(&problem))?;
    node.forget_hosting_problem();
    let server_directory = node.device_files().hosted_server_directory();
    match fs::remove_dir_all(&server_directory) {
        Err(problem) if problem.kind() != ErrorKind::NotFound => {
            Err(describe_not_removed(&problem))
        }
        _ => Ok(()),
    }
}

fn start_hosted_server(
    node: &Node,
    record: &HostedServerRecord,
) -> Result<HostedAppServer, NodeError> {
    let listener = bind_hosted_listener(record.port)?;
    let server_directory = node.device_files().hosted_server_directory();
    let front_door = node.peer_side()?.front_door();
    let endpoint = HostedEndpoint::open(front_door, &server_directory)?;
    HostedAppServer::start(listener, endpoint, &server_directory)
}

fn describe_not_removed(problem: &std::io::Error) -> NodeError {
    NodeError::HostedServerNotRemoved(problem.to_string())
}
