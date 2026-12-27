use std::future::poll_fn;
use std::io::{self, IoSliceMut};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::ready;

use quinn::udp::{RecvMeta, Transmit};
use quinn::{AsyncUdpSocket, Runtime, TokioRuntime, UdpPoller};
use socket2::{Domain, Protocol, Socket, Type};

use crate::doorkeeper::{Letter, Route};
use crate::network::write_plainly;
use crate::surroundings::Surroundings;

const ANY_PORT: u16 = 0;
const EVERY_OLDER_IP: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);

pub(crate) const LARGEST_ARRIVAL: usize = 64 * 1024;

pub(crate) struct OuterArrival {
    pub(crate) route: Route,
    pub(crate) length: usize,
    pub(crate) datagram_length: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct OuterSocket {
    socket: Arc<dyn AsyncUdpSocket>,
    place: SocketAddr,
    surroundings: Arc<Mutex<Surroundings>>,
}

impl OuterSocket {
    pub(crate) fn new(
        socket: Arc<dyn AsyncUdpSocket>,
        surroundings: Surroundings,
    ) -> io::Result<Self> {
        Ok(Self {
            place: socket.local_addr()?,
            socket,
            surroundings: Arc::new(Mutex::new(surroundings)),
        })
    }

    pub(crate) fn surroundings(&self) -> MutexGuard<'_, Surroundings> {
        self.surroundings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn place(&self) -> SocketAddr {
        self.place
    }

    pub(crate) fn may_fragment(&self) -> bool {
        self.socket.may_fragment()
    }

    pub(crate) fn create_poller(&self) -> Pin<Box<dyn UdpPoller>> {
        Arc::clone(&self.socket).create_io_poller()
    }

    pub(crate) async fn wait_until_writable(&self) -> io::Result<()> {
        let mut poller = self.create_poller();
        poll_fn(|context| poller.as_mut().poll_writable(context)).await
    }

    pub(crate) fn send(&self, letter: &Letter) -> io::Result<()> {
        let surroundings = self.surroundings();
        if !surroundings.allows(letter.route.remote.ip()) {
            return Ok(());
        }
        let called_ip = letter.route.local.map(|place| place.ip());
        let own_source = surroundings.choose_source(called_ip);
        drop(surroundings);

        self.socket.try_send(&Transmit {
            destination: self.write_for_this_family(letter.route.remote),
            ecn: None,
            contents: &letter.datagram,
            segment_size: None,
            src_ip: own_source,
        })
    }

    pub(crate) fn send_or_lose(&self, letter: &Letter) -> io::Result<()> {
        match self.send(letter) {
            Err(problem) if problem.kind() == io::ErrorKind::WouldBlock => {
                Ok(())
            }
            outcome => outcome,
        }
    }

    pub(crate) async fn receive(
        &self,
        buffer: &mut [u8],
    ) -> io::Result<OuterArrival> {
        loop {
            let meta = match self.receive_once(buffer).await {
                Err(problem)
                    if problem.kind() == io::ErrorKind::ConnectionReset =>
                {
                    continue;
                }
                outcome => outcome?,
            };
            let remote = write_plainly(meta.addr);
            if !self.surroundings().allows(remote.ip()) {
                continue;
            }

            let own_port = self.place.port();
            let called_place =
                meta.dst_ip.map(|ip| SocketAddr::new(ip, own_port));
            return Ok(OuterArrival {
                route: Route {
                    remote,
                    local: called_place.map(write_plainly),
                },
                length: meta.len,
                datagram_length: meta.stride,
            });
        }
    }

    async fn receive_once(&self, buffer: &mut [u8]) -> io::Result<RecvMeta> {
        poll_fn(|context| {
            let mut metas = [RecvMeta::default()];
            let mut buffers = [IoSliceMut::new(buffer)];
            let received =
                self.socket.poll_recv(context, &mut buffers, &mut metas);
            let outcome = ready!(received);
            outcome.map(|_count| metas[0]).into()
        })
        .await
    }

    fn write_for_this_family(&self, remote: SocketAddr) -> SocketAddr {
        match remote {
            SocketAddr::V4(remote) if self.place.is_ipv6() => {
                let mapped_ip = remote.ip().to_ipv6_mapped();
                SocketAddr::from((mapped_ip, remote.port()))
            }
            _ => remote,
        }
    }
}

pub(crate) fn bind_near(
    ip: IpAddr,
    preferred_ports: &[u16],
) -> io::Result<Arc<dyn AsyncUdpSocket>> {
    let mut bound = Err(io::ErrorKind::AddrNotAvailable.into());
    for place in list_places(ip, preferred_ports) {
        bound = bind_at(place);
        if bound.is_ok() {
            break;
        }
    }
    TokioRuntime.wrap_udp_socket(bound?)
}

fn list_places(ip: IpAddr, preferred_ports: &[u16]) -> Vec<SocketAddr> {
    let older_ip = ip.is_unspecified().then_some(EVERY_OLDER_IP);
    let mut places = Vec::new();
    for ip in [Some(ip), older_ip].into_iter().flatten() {
        for port in preferred_ports.iter().chain(&[ANY_PORT]) {
            places.push(SocketAddr::new(ip, *port));
        }
    }
    places
}

fn bind_at(place: SocketAddr) -> io::Result<UdpSocket> {
    let domain = Domain::for_address(place);
    let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
    if place.is_ipv6() {
        socket.set_only_v6(false)?;
    }
    socket.bind(&place.into())?;
    Ok(socket.into())
}
