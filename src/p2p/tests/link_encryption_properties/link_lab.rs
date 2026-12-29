use std::io;
use std::net::{Ipv4Addr, UdpSocket};
use std::sync::Arc;
use std::time::Duration;

use orchestration_p2p::link_encryption::configure_endpoint;
use quinn::{
    ClientConfig, Connection, Endpoint, EndpointConfig, RecvStream,
    ServerConfig, TokioRuntime, VarInt,
};
use tokio::runtime::{Builder, Runtime};
use tokio::time::timeout;

pub const HANDSHAKE_CASES: u32 = 24;
pub const LAB_STREAMS: u32 = 1;
pub const LAB_PROTOCOL: &[u8] = b"lab/1";
pub const SHOWN_NAME: &str = "peer";
pub const QUIET_TIME: Duration = Duration::from_millis(300);
const ANSWER_LIMIT: Duration = Duration::from_secs(5);
const HANGING_UP: VarInt = VarInt::from_u32(0);
const PROBE: &[u8] = b"are you there";

pub struct Meeting {
    pub laptop: Endpoint,
    pub home: Endpoint,
    pub link: Option<(Connection, Connection)>,
}

pub fn build_runtime() -> io::Result<Runtime> {
    Builder::new_current_thread().enable_all().build()
}

pub fn open_local_socket() -> io::Result<UdpSocket> {
    UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
}

fn open_endpoint(
    settings: EndpointConfig,
    accepting: Option<ServerConfig>,
) -> io::Result<Endpoint> {
    Endpoint::new(
        settings,
        accepting,
        open_local_socket()?,
        Arc::new(TokioRuntime),
    )
}

pub fn open_caller() -> io::Result<Endpoint> {
    open_endpoint(configure_endpoint(), None)
}

pub fn open_host(accepting: ServerConfig) -> io::Result<Endpoint> {
    open_endpoint(configure_endpoint(), Some(accepting))
}

async fn answer_one_caller(home: &Endpoint) -> Option<Connection> {
    let arrival = timeout(ANSWER_LIMIT, home.accept()).await;
    arrival.ok()??.await.ok()
}

pub async fn meet(
    dialing: ClientConfig,
    accepting: ServerConfig,
) -> io::Result<Meeting> {
    meet_with_laptop(configure_endpoint(), dialing, accepting).await
}

pub fn can_link(
    dialing: ClientConfig,
    accepting: ServerConfig,
) -> io::Result<bool> {
    let meeting = build_runtime()?.block_on(meet(dialing, accepting))?;
    Ok(meeting.link.is_some())
}

pub async fn meet_with_laptop(
    laptop_settings: EndpointConfig,
    dialing: ClientConfig,
    accepting: ServerConfig,
) -> io::Result<Meeting> {
    let home = open_host(accepting)?;
    let laptop = open_endpoint(laptop_settings, None)?;

    let connecting = laptop
        .connect_with(dialing, home.local_addr()?, SHOWN_NAME)
        .map_err(io::Error::other)?;
    let dialing = async {
        let dialed = connecting.await;
        if dialed.is_err() {
            home.close(HANGING_UP, SHOWN_NAME.as_bytes());
        }
        dialed
    };
    let (dialed, answered) = tokio::join!(dialing, answer_one_caller(&home));

    let link = dialed.ok().zip(answered);
    Ok(Meeting { laptop, home, link })
}

pub async fn hears_probe(from: &Connection, to: &Connection) -> bool {
    let calling = async {
        let (mut sender, mut receiver) = from.open_bi().await.ok()?;
        sender.write_all(PROBE).await.ok()?;
        hear_probe(&mut receiver).await
    };
    let answering = async {
        let (mut sender, mut receiver) = to.accept_bi().await.ok()?;
        hear_probe(&mut receiver).await?;
        sender.write_all(PROBE).await.ok()
    };
    let exchange = async { tokio::join!(calling, answering) };
    let exchanged = timeout(QUIET_TIME, exchange).await;
    matches!(exchanged, Ok((Some(()), Some(()))))
}

async fn hear_probe(receiver: &mut RecvStream) -> Option<()> {
    let mut heard = [0; PROBE.len()];
    receiver.read_exact(&mut heard).await.ok()?;
    (heard == PROBE).then_some(())
}
