use std::future::Future;
use std::io;
use std::net::TcpListener as StandardTcpListener;
use std::thread::{self, JoinHandle};

use tokio::net::TcpListener;
use tokio::sync::oneshot;

use crate::support::error_description::describe;

pub const ADDRESS_SCHEME: &str = "http://";
const LOOPBACK_ADDRESS: &str = "127.0.0.1:0";

#[derive(Debug)]
pub struct BoundListener {
    pub listener: StandardTcpListener,
    pub address: String,
}

#[derive(Debug)]
pub struct ServingThread {
    pub shutdown: oneshot::Sender<()>,
    pub thread: JoinHandle<()>,
}

pub fn bind_listener(
    listen_address: &str,
) -> Result<StandardTcpListener, String> {
    let listener =
        StandardTcpListener::bind(listen_address).map_err(describe)?;
    listener.set_nonblocking(true).map_err(describe)?;
    Ok(listener)
}

pub fn bind_on_loopback() -> Result<BoundListener, String> {
    let listener = bind_listener(LOOPBACK_ADDRESS)?;
    let local_address = listener.local_addr().map_err(describe)?;
    let address = format!("{ADDRESS_SCHEME}{local_address}");
    Ok(BoundListener { listener, address })
}

pub fn spawn_serving_thread<Serving>(
    listener: StandardTcpListener,
    serve: impl FnOnce(TcpListener) -> Serving + Send + 'static,
    server_name: &'static str,
) -> ServingThread
where
    Serving: Future<Output = io::Result<()>>,
{
    let (shutdown, shutdown_signal) = oneshot::channel();
    let thread = thread::spawn(move || {
        serve_until_stopped(listener, serve, shutdown_signal, server_name);
    });
    ServingThread { shutdown, thread }
}

fn serve_until_stopped<Serving>(
    listener: StandardTcpListener,
    serve: impl FnOnce(TcpListener) -> Serving,
    shutdown_signal: oneshot::Receiver<()>,
    server_name: &str,
) where
    Serving: Future<Output = io::Result<()>>,
{
    let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    runtime.block_on(async move {
        let Ok(listener) = TcpListener::from_std(listener) else {
            return;
        };
        tokio::select! {
            served = serve(listener) => {
                if let Err(error) = served {
                    eprintln!("the {server_name} stopped: {error}");
                }
            }
            Ok(()) = shutdown_signal => {}
        }
    });
}
