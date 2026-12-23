use std::io;
use std::net::{Ipv4Addr, TcpListener};

use crate::node_error::NodeError;

pub(super) fn bind_hosted_listener(
    port: u16,
) -> Result<TcpListener, NodeError> {
    open_local_listener(port).map_err(|problem| {
        NodeError::AppServerPortUnavailable {
            port,
            problem: problem.to_string(),
        }
    })
}

fn open_local_listener(port: u16) -> io::Result<TcpListener> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}
