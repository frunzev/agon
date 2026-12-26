use std::io::{Error, ErrorKind};
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{
    AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader,
    copy_bidirectional,
};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{sleep, timeout};

const CONNECT_LIMIT: Duration = Duration::from_secs(10);
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(50);
const ANY_FREE_PORT: u16 = 0;
const ENCRYPTED_WEB_PORT: &str = "443";
const TUNNEL_METHOD: &str = "CONNECT";
const PORT_SEPARATOR: char = ':';
const LONGEST_REQUEST_HEAD: u64 = 16 * 1024;
const TUNNEL_OPENED: &str = "HTTP/1.1 200 Connection Established\r\n\r\n";
const HOST_REFUSED: &str =
    "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const HOST_UNREACHABLE: &str = "HTTP/1.1 502 Bad Gateway\r\n\
     Content-Length: 0\r\nConnection: close\r\n\r\n";

#[derive(Debug)]
pub struct EgressProxy {
    port: u16,
    serving: JoinHandle<()>,
}

impl EgressProxy {
    pub async fn start(allowed_hosts: &[String]) -> Result<Self, Error> {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_FREE_PORT)).await?;
        let port = listener.local_addr()?.port();
        let serving =
            tokio::spawn(serve_clients(listener, Arc::from(allowed_hosts)));
        Ok(Self { port, serving })
    }

    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for EgressProxy {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

#[must_use]
pub fn find_allowed_host(
    request_line: &str,
    allowed_hosts: &[String],
) -> Option<String> {
    let mut words = request_line.split_whitespace();
    if words.next() != Some(TUNNEL_METHOD) {
        return None;
    }
    let (host, port) = words.next()?.rsplit_once(PORT_SEPARATOR)?;
    let is_allowed = allowed_hosts
        .iter()
        .any(|allowed_host| allowed_host.eq_ignore_ascii_case(host));
    if !is_allowed || port != ENCRYPTED_WEB_PORT {
        return None;
    }
    Some(host.to_owned())
}

async fn serve_clients(listener: TcpListener, allowed_hosts: Arc<[String]>) {
    let mut tunnels = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let Ok((client, _address)) = accepted else {
                    sleep(ACCEPT_RETRY_PAUSE).await;
                    continue;
                };
                let hosts = Arc::clone(&allowed_hosts);
                tunnels.spawn(serve_client(client, hosts));
            }
            Some(_ended_tunnel) = tunnels.join_next() => {}
        }
    }
}

async fn serve_client(
    client: TcpStream,
    allowed_hosts: Arc<[String]>,
) -> Result<(), Error> {
    let mut client = BufReader::new(client);
    let request_line = read_request_line(&mut client).await?;
    let Some(host) = find_allowed_host(&request_line, &allowed_hosts) else {
        return client.write_all(HOST_REFUSED.as_bytes()).await;
    };

    let target = format!("{host}{PORT_SEPARATOR}{ENCRYPTED_WEB_PORT}");
    let connecting = timeout(CONNECT_LIMIT, TcpStream::connect(target));
    let Ok(Ok(mut site)) = connecting.await else {
        return client.write_all(HOST_UNREACHABLE.as_bytes()).await;
    };
    client.write_all(TUNNEL_OPENED.as_bytes()).await?;
    copy_bidirectional(&mut client, &mut site).await?;
    Ok(())
}

async fn read_request_line(
    client: &mut BufReader<TcpStream>,
) -> Result<String, Error> {
    let mut head = client.take(LONGEST_REQUEST_HEAD);
    let mut request_line = String::new();
    head.read_line(&mut request_line).await?;
    loop {
        let mut header = String::new();
        let read_length = head.read_line(&mut header).await?;
        if read_length == 0 {
            return Err(Error::from(ErrorKind::UnexpectedEof));
        }
        if header.trim().is_empty() {
            return Ok(request_line);
        }
    }
}
