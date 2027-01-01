use std::future::poll_fn;
use std::io::{Error, ErrorKind};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;
#[cfg(target_os = "linux")]
use std::{env, fs};

use tokio::io::{
    AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt,
    BufReader,
};
#[cfg(target_os = "linux")]
use tokio::net::UnixListener;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::{sleep, timeout};
#[cfg(target_os = "linux")]
use uuid::Uuid;

use super::tunnel_carrying::carry_until_quiet;

const CONNECT_LIMIT: Duration = Duration::from_secs(10);
const QUIET_TUNNEL_LIMIT: Duration = Duration::from_mins(30);
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(50);
const ANY_FREE_PORT: u16 = 0;
#[cfg(target_os = "linux")]
const SOCKET_NAME_START: &str = "agon-egress-";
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
    socket: Option<PathBuf>,
    serving: Vec<JoinHandle<()>>,
}

impl EgressProxy {
    pub async fn start(allowed_hosts: &[String]) -> Result<Self, Error> {
        let listener =
            TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_FREE_PORT)).await?;
        let port = listener.local_addr()?.port();
        let allowed_hosts: Arc<[String]> = Arc::from(allowed_hosts);
        let hosts = Arc::clone(&allowed_hosts);
        let serving = tokio::spawn(async move {
            serve_clients(|context| listener.poll_accept(context), hosts)
                .await;
        });
        let mut proxy = Self {
            port,
            socket: None,
            serving: vec![serving],
        };
        #[cfg(target_os = "linux")]
        proxy.open_socket(allowed_hosts)?;
        Ok(proxy)
    }

    #[cfg(target_os = "linux")]
    fn open_socket(
        &mut self,
        allowed_hosts: Arc<[String]>,
    ) -> Result<(), Error> {
        let name = format!("{SOCKET_NAME_START}{}", Uuid::new_v4());
        let socket = env::temp_dir().join(name);
        let listener = UnixListener::bind(&socket)?;
        self.socket = Some(socket);
        self.serving.push(tokio::spawn(async move {
            serve_clients(
                |context| listener.poll_accept(context),
                allowed_hosts,
            )
            .await;
        }));
        Ok(())
    }

    #[must_use]
    pub fn socket(&self) -> Option<PathBuf> {
        self.socket.clone()
    }

    #[must_use]
    pub fn port(&self) -> u16 {
        self.port
    }
}

impl Drop for EgressProxy {
    fn drop(&mut self) {
        for serving in &self.serving {
            serving.abort();
        }
        #[cfg(target_os = "linux")]
        if let Some(socket) = &self.socket {
            let _already_gone = fs::remove_file(socket);
        }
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

async fn serve_clients<Client, Address>(
    mut poll_accept: impl FnMut(
        &mut Context<'_>,
    ) -> Poll<Result<(Client, Address), Error>>,
    allowed_hosts: Arc<[String]>,
) where
    Client: AsyncRead + AsyncWrite + Unpin + Send + 'static,
{
    let mut tunnels = JoinSet::new();
    loop {
        tokio::select! {
            accepted = poll_fn(&mut poll_accept) => {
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
    client: impl AsyncRead + AsyncWrite + Unpin,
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
    carry_until_quiet(&mut client, &mut site, QUIET_TUNNEL_LIMIT).await
}

async fn read_request_line(
    client: &mut BufReader<impl AsyncRead + Unpin>,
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
