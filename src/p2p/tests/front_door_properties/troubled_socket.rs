use std::io::{self, ErrorKind, IoSliceMut};
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll};

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_error::PeerError;
use quinn::udp::{RecvMeta, Transmit};
use quinn::{AsyncUdpSocket, Runtime, TokioRuntime, UdpPoller};

use crate::own_machine::inside_own_machine;
use crate::town::{ANY_PORT, Machine, pair};

#[derive(Debug, Default)]
pub struct Troubles {
    pub sending: Mutex<Vec<ErrorKind>>,
    pub receiving: Mutex<Vec<ErrorKind>>,
}

#[derive(Debug)]
struct TroubledSocket {
    socket: Arc<dyn AsyncUdpSocket>,
    troubles: Troubles,
}

impl AsyncUdpSocket for TroubledSocket {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        Arc::clone(&self.socket).create_io_poller()
    }

    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        meet_next(&self.troubles.sending)?;
        self.socket.try_send(transmit)
    }

    fn poll_recv(
        &self,
        context: &mut Context<'_>,
        buffers: &mut [IoSliceMut<'_>],
        metas: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        meet_next(&self.troubles.receiving)?;
        self.socket.poll_recv(context, buffers, metas)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

fn meet_next(troubles: &Mutex<Vec<ErrorKind>>) -> io::Result<()> {
    let mut troubles = troubles.lock().unwrap_or_else(PoisonError::into_inner);
    match troubles.pop() {
        Some(trouble) => Err(trouble.into()),
        None => Ok(()),
    }
}

pub fn open_troubled_pair(
    secrets: &[EndpointSecret; 2],
    ip: IpAddr,
    troubles: Troubles,
) -> Result<(Machine, Machine), PeerError> {
    let socket = UdpSocket::bind((ip.to_canonical(), ANY_PORT))
        .and_then(|socket| TokioRuntime.wrap_udp_socket(socket))
        .map_err(PeerError::Socket)?;
    let troubled_socket = Arc::new(TroubledSocket { socket, troubles });
    let front_door =
        FrontDoor::open_on(troubled_socket, inside_own_machine())?;
    let troubled_machine = Machine::open_behind(front_door, &secrets[0])?;
    let friend = Machine::open(&secrets[1], ip)?;
    pair(&troubled_machine, &friend)?;
    Ok((troubled_machine, friend))
}
