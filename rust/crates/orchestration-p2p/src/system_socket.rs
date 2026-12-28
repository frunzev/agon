use std::io::{self, ErrorKind, IoSliceMut};
use std::net::{SocketAddr, UdpSocket as StandardUdpSocket};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use quinn::udp::{RecvMeta, Transmit, UdpSocketState};
use quinn::{AsyncUdpSocket, Runtime, TokioRuntime, UdpPoller};
use socket2::{Domain, Protocol, Socket, Type};
use tokio::io::Interest;
use tokio::net::UdpSocket;

use crate::lasting_socket::SocketBinder;

#[derive(Debug)]
pub struct SystemBinder;

impl SocketBinder for SystemBinder {
    fn bind(&self, place: SocketAddr) -> io::Result<Arc<dyn AsyncUdpSocket>> {
        let domain = Domain::for_address(place);
        let socket = Socket::new(domain, Type::DGRAM, Some(Protocol::UDP))?;
        if place.is_ipv6() {
            socket.set_only_v6(false)?;
        }
        socket.bind(&place.into())?;
        Ok(Arc::new(SystemSocket::new(socket.into())?))
    }
}

#[derive(Debug)]
pub struct SystemSocket {
    sending: Arc<dyn AsyncUdpSocket>,
    receiving: UdpSocket,
    receiving_state: UdpSocketState,
}

impl SystemSocket {
    pub fn new(sending: StandardUdpSocket) -> io::Result<Self> {
        let receiving = sending.try_clone()?;
        Ok(Self {
            sending: TokioRuntime.wrap_udp_socket(sending)?,
            receiving_state: UdpSocketState::new((&receiving).into())?,
            receiving: UdpSocket::from_std(receiving)?,
        })
    }
}

impl AsyncUdpSocket for SystemSocket {
    fn poll_recv(
        &self,
        context: &mut Context<'_>,
        buffers: &mut [IoSliceMut<'_>],
        metas: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        loop {
            ready!(self.receiving.poll_recv_ready(context))?;
            let received = self.receiving.try_io(Interest::READABLE, || {
                let socket = (&self.receiving).into();
                self.receiving_state.recv(socket, buffers, metas)
            });
            match received {
                Err(problem) if problem.kind() == ErrorKind::WouldBlock => {}
                outcome => return Poll::Ready(outcome),
            }
        }
    }

    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        Arc::clone(&self.sending).create_io_poller()
    }

    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        self.sending.try_send(transmit)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.sending.local_addr()
    }

    fn may_fragment(&self) -> bool {
        self.sending.may_fragment()
    }
}
