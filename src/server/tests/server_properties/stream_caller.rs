use std::sync::Arc;

use orchestration_security::request_signing::RequestReceiver;
use orchestration_server::{build_router, serve_stream};
use tokio::io::{DuplexStream, duplex};

use crate::test_client::TestServer;

pub const ROAD_LENGTH: usize = 1024 * 1024;
pub const HEALTHY_ANSWER_START: &[u8] = b"HTTP/1.1 200";

pub fn begin_serving(test: &TestServer) -> DuplexStream {
    let (caller, stream) = duplex(ROAD_LENGTH);
    let router =
        build_router(Arc::clone(&test.server), RequestReceiver::WebServer);
    tokio::spawn(serve_stream(stream, router));
    caller
}
