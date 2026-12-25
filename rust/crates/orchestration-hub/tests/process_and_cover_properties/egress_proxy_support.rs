use std::future::Future;
use std::io;
use std::net::Ipv4Addr;
use std::sync::Mutex;
use std::time::Duration;

use orchestration_hub::egress_proxy::EgressProxy;
use proptest::prelude::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

pub const PROXY_CASES: u32 = 12;
pub const LOCAL_SITE: &str = "127.0.0.1";
pub const ENCRYPTED_WEB_PORT: u16 = 443;
pub static LOCAL_SITE_PORT: Mutex<()> = Mutex::new(());
const TIME_LIMIT: Duration = Duration::from_secs(20);

pub fn run_within_limit<Output>(
    work: impl Future<Output = Result<Output, io::Error>>,
) -> Result<Output, TestCaseError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|problem| describe_failure(&problem))?;
    let finished = runtime.block_on(async { timeout(TIME_LIMIT, work).await });
    finished
        .map_err(|_| TestCaseError::fail("the proxy did not answer"))?
        .map_err(|problem| describe_failure(&problem))
}

fn describe_failure(problem: &io::Error) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

pub async fn collect_answer(mut client: TcpStream) -> String {
    let mut answer = Vec::new();
    let mut buffer = [0; 1024];
    while let Ok(length @ 1..) = client.read(&mut buffer).await {
        answer.extend_from_slice(&buffer[..length]);
    }
    String::from_utf8_lossy(&answer).into_owned()
}

pub async fn ask_proxy(
    proxy: &EgressProxy,
    request: &[u8],
) -> Result<String, io::Error> {
    let address = (Ipv4Addr::LOCALHOST, proxy.port());
    let mut client = TcpStream::connect(address).await?;
    client.write_all(request).await?;
    client.shutdown().await?;
    Ok(collect_answer(client).await)
}

pub fn write_request(host: &str, header_count: usize) -> String {
    let headers = "Proxy-Header: value\r\n".repeat(header_count);
    format!("CONNECT {host}:443 HTTP/1.1\r\n{headers}\r\n")
}
