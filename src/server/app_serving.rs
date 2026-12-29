use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::serve::Listener;
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;
use orchestration_security::request_signing::RequestReceiver;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpListener;
use tokio::task::JoinSet;

use crate::router::build_router;
use crate::scheduler::run_scheduler;
use crate::server::SharedServer;

const LONGEST_HEAD_TIME: Duration = Duration::from_secs(30);
const LONGEST_HEAD_BYTES: usize = 64 * 1024;

pub async fn serve_app_server(
    mut listener: TcpListener,
    server: SharedServer,
    stop: impl Future<Output = ()>,
) {
    let router = build_router(Arc::clone(&server), RequestReceiver::WebServer);
    tokio::select! {
        () = serve_callers(&mut listener, &router) => {}
        () = run_scheduler(server) => {}
        () = stop => {}
    }
}

async fn serve_callers(listener: &mut TcpListener, router: &Router) {
    let mut callers = JoinSet::new();
    loop {
        let (stream, _address) = Listener::accept(listener).await;
        callers.spawn(serve_stream(stream, router.clone()));
        while callers.try_join_next().is_some() {}
    }
}

pub async fn serve_stream<Stream>(
    stream: Stream,
    router: Router,
) -> hyper::Result<()>
where
    Stream: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let service = TowerToHyperService::new(router);
    http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(LONGEST_HEAD_TIME)
        .max_buf_size(LONGEST_HEAD_BYTES)
        .half_close(true)
        .serve_connection(TokioIo::new(stream), service)
        .await
}
