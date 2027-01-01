use std::io::{Error, ErrorKind};
use std::net::{self, Ipv4Addr, SocketAddr};
use std::thread;
use std::time::Duration;

use tokio::io::{
    AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader,
    copy_bidirectional,
};
use tokio::net::{TcpListener, TcpStream, lookup_host};
use tokio::runtime::Builder;
use tokio::sync::oneshot::{Receiver, Sender, channel};
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

const CONNECT_LIMIT: Duration = Duration::from_secs(10);
const REQUEST_LIMIT: Duration = Duration::from_secs(10);
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(50);
const MOST_TUNNELS: usize = 64;
const ANY_FREE_PORT: u16 = 0;
const ENCRYPTED_WEB_PORT: &str = "443";
const TUNNEL_METHOD: &str = "CONNECT";
const PORT_SEPARATOR: char = ':';
const LONGEST_REQUEST_HEAD: u64 = 16 * 1024;
const TUNNEL_OPENED: &str = "HTTP/1.1 200 Connection Established\r\n\r\n";
const SITE_REFUSED: &str =
    "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const SITE_UNREACHABLE: &str = "HTTP/1.1 502 Bad Gateway\r\n\
     Content-Length: 0\r\nConnection: close\r\n\r\n";
const PRIVATE_RANGES: [(Ipv4Addr, u32); 13] = [
    (Ipv4Addr::UNSPECIFIED, 8),
    (Ipv4Addr::new(10, 0, 0, 0), 8),
    (Ipv4Addr::new(100, 64, 0, 0), 10),
    (Ipv4Addr::new(127, 0, 0, 0), 8),
    (Ipv4Addr::new(169, 254, 0, 0), 16),
    (Ipv4Addr::new(172, 16, 0, 0), 12),
    (Ipv4Addr::new(192, 0, 0, 0), 24),
    (Ipv4Addr::new(192, 0, 2, 0), 24),
    (Ipv4Addr::new(192, 168, 0, 0), 16),
    (Ipv4Addr::new(198, 18, 0, 0), 15),
    (Ipv4Addr::new(198, 51, 100, 0), 24),
    (Ipv4Addr::new(203, 0, 113, 0), 24),
    (Ipv4Addr::new(224, 0, 0, 0), 3),
];

#[derive(Debug)]
pub struct PublicGate {
    port: u16,
    _closing: Sender<()>,
}

impl PublicGate {
    pub fn open() -> Result<Self, Error> {
        let place = (Ipv4Addr::LOCALHOST, ANY_FREE_PORT);
        let listener = net::TcpListener::bind(place)?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let runtime = Builder::new_current_thread().enable_all().build()?;
        let listener = {
            let _entered_runtime = runtime.enter();
            TcpListener::from_std(listener)?
        };
        let (closing, closed) = channel();
        thread::spawn(move || {
            runtime.block_on(serve_until_closed(listener, closed));
        });
        Ok(Self {
            port,
            _closing: closing,
        })
    }

    #[must_use]
    pub fn address(&self) -> String {
        format!("http://{}:{}", Ipv4Addr::LOCALHOST, self.port)
    }
}

#[must_use]
pub fn is_public_address(address: Ipv4Addr) -> bool {
    !PRIVATE_RANGES.iter().any(|(start, length)| {
        let mask = u32::MAX << (u32::BITS - length);
        address.to_bits() & mask == start.to_bits()
    })
}

async fn serve_until_closed(listener: TcpListener, closed: Receiver<()>) {
    tokio::select! {
        () = serve_sandboxes(listener) => {}
        _ending = closed => {}
    }
}

async fn serve_sandboxes(listener: TcpListener) {
    let mut tunnels = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept(), if tunnels.len() < MOST_TUNNELS => {
                let Ok((client, _address)) = accepted else {
                    sleep(ACCEPT_RETRY_PAUSE).await;
                    continue;
                };
                tunnels.spawn(serve_connection(client));
            }
            Some(_ended_tunnel) = tunnels.join_next() => {}
        }
    }
}

async fn serve_connection(client: TcpStream) -> Result<(), Error> {
    let mut client = BufReader::new(client);
    let reading = read_wanted_site(&mut client);
    let wanted_site = timeout(REQUEST_LIMIT, reading).await??;
    let Some(site) = wanted_site else {
        return client.write_all(SITE_REFUSED.as_bytes()).await;
    };
    let addresses = find_public_addresses(&site).await;
    if addresses.is_empty() {
        return client.write_all(SITE_REFUSED.as_bytes()).await;
    }
    let Some(mut connection) = connect_to_any(&addresses).await else {
        return client.write_all(SITE_UNREACHABLE.as_bytes()).await;
    };
    client.write_all(TUNNEL_OPENED.as_bytes()).await?;
    copy_bidirectional(&mut client, &mut connection).await?;
    Ok(())
}

async fn read_wanted_site(
    client: &mut BufReader<TcpStream>,
) -> Result<Option<String>, Error> {
    let mut head = client.take(LONGEST_REQUEST_HEAD);
    let mut request_line = String::new();
    head.read_line(&mut request_line).await?;
    loop {
        let mut header = String::new();
        if head.read_line(&mut header).await? == 0 {
            return Err(Error::from(ErrorKind::UnexpectedEof));
        }
        if header.trim().is_empty() {
            return Ok(find_wanted_site(&request_line));
        }
    }
}

fn find_wanted_site(request_line: &str) -> Option<String> {
    let mut words = request_line.split_whitespace();
    if words.next() != Some(TUNNEL_METHOD) {
        return None;
    }
    let site = words.next()?;
    let (_host, port) = site.rsplit_once(PORT_SEPARATOR)?;
    (port == ENCRYPTED_WEB_PORT).then(|| site.to_owned())
}

async fn find_public_addresses(site: &str) -> Vec<SocketAddr> {
    let looking_up = timeout(CONNECT_LIMIT, lookup_host(site));
    let Ok(Ok(addresses)) = looking_up.await else {
        return Vec::new();
    };
    let mut public_addresses = Vec::new();
    for address in addresses {
        if let SocketAddr::V4(found) = address
            && is_public_address(*found.ip())
        {
            public_addresses.push(address);
        }
    }
    public_addresses
}

async fn connect_to_any(addresses: &[SocketAddr]) -> Option<TcpStream> {
    for address in addresses {
        let connecting = timeout(CONNECT_LIMIT, TcpStream::connect(address));
        if let Ok(Ok(connection)) = connecting.await {
            return Some(connection);
        }
    }
    None
}
