use std::fmt;
use std::io::{self, ErrorKind, IoSliceMut};
use std::net::{SocketAddr, UdpSocket as StandardUdpSocket};
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, ready};

use quinn::udp::{RecvMeta, Transmit, UdpSocketState};
use quinn::{AsyncUdpSocket, Runtime, TokioRuntime, UdpPoller};
use socket2::{Domain, Protocol, Socket, Type};
use tokio::io::{Interest, Ready};
use tokio::net::UdpSocket;

use crate::lasting_socket::SocketBinder;

const ARRIVAL_OR_FAILURE: Interest = Interest::READABLE.add(Interest::ERROR);

type Waiting = Pin<Box<dyn Future<Output = io::Result<Ready>> + Send>>;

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

pub struct SystemSocket {
    sending: Arc<dyn AsyncUdpSocket>,
    receiving: Arc<UdpSocket>,
    receiving_state: UdpSocketState,
    waiting: Mutex<Option<Waiting>>,
}

impl fmt::Debug for SystemSocket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SystemSocket")
            .field("receiving", &self.receiving)
            .finish_non_exhaustive()
    }
}

impl SystemSocket {
    pub fn new(sending: StandardUdpSocket) -> io::Result<Self> {
        let receiving = sending.try_clone()?;
        Ok(Self {
            sending: TokioRuntime.wrap_udp_socket(sending)?,
            receiving_state: UdpSocketState::new((&receiving).into())?,
            receiving: Arc::new(UdpSocket::from_std(receiving)?),
            waiting: Mutex::default(),
        })
    }

    fn poll_arrival_or_failure(
        &self,
        context: &mut Context<'_>,
    ) -> Poll<io::Result<Ready>> {
        let mut waiting =
            self.waiting.lock().unwrap_or_else(PoisonError::into_inner);
        let mut current = waiting.take().unwrap_or_else(|| {
            let receiving = Arc::clone(&self.receiving);
            Box::pin(async move { receiving.ready(ARRIVAL_OR_FAILURE).await })
        });
        let readiness = current.as_mut().poll(context);
        if readiness.is_pending() {
            *waiting = Some(current);
        }
        readiness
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
            let readiness = ready!(self.poll_arrival_or_failure(context))?;
            // tokio clears the readiness of one kind of event at a time.
            let event = if readiness.is_error() {
                Interest::ERROR
            } else {
                Interest::READABLE
            };
            let received = self.receiving.try_io(event, || {
                let socket = (&*self.receiving).into();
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
