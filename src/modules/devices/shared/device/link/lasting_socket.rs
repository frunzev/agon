use std::fmt::Debug;
use std::io::{self, ErrorKind, IoSliceMut};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use quinn::udp::{RecvMeta, Transmit};
use quinn::{AsyncUdpSocket, UdpPoller};
use tokio::time::{Interval, MissedTickBehavior, interval};

const BINDING_INTERVAL: Duration = Duration::from_millis(250);

type SharedSocket = Arc<dyn AsyncUdpSocket>;

pub trait SocketBinder: Debug + Send + Sync {
    fn bind(&self, place: SocketAddr) -> io::Result<SharedSocket>;
}

#[derive(Debug)]
pub struct LastingSocket {
    binder: Arc<dyn SocketBinder>,
    place: SocketAddr,
    socket: Mutex<Option<SharedSocket>>,
    binding_times: Mutex<Interval>,
}

impl LastingSocket {
    pub fn open(
        binder: Arc<dyn SocketBinder>,
        place: SocketAddr,
    ) -> io::Result<Self> {
        let socket = binder.bind(place)?;
        let mut binding_times = interval(BINDING_INTERVAL);
        binding_times.set_missed_tick_behavior(MissedTickBehavior::Delay);
        Ok(Self {
            binder,
            place: socket.local_addr()?,
            socket: Mutex::new(Some(socket)),
            binding_times: Mutex::new(binding_times),
        })
    }

    fn current_socket(&self) -> Option<SharedSocket> {
        self.lock_socket().clone()
    }

    fn poll_next_binding(&self, context: &mut Context<'_>) -> Poll<()> {
        let mut binding_times = self
            .binding_times
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        binding_times.poll_tick(context).map(|_binding_time| ())
    }

    fn bind_again(&self) {
        let mut socket = self.lock_socket();
        *socket = None;
        *socket = self.binder.bind(self.place).ok();
    }

    fn lock_socket(&self) -> MutexGuard<'_, Option<SharedSocket>> {
        self.socket.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl AsyncUdpSocket for LastingSocket {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        Box::pin(LastingPoller {
            socket: self,
            waiting_poller: None,
        })
    }

    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        self.current_socket()
            .map_or(Ok(()), |socket| socket.try_send(transmit))
    }

    fn poll_recv(
        &self,
        context: &mut Context<'_>,
        buffers: &mut [IoSliceMut<'_>],
        metas: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        loop {
            if let Some(socket) = self.current_socket() {
                let received =
                    ready!(socket.poll_recv(context, buffers, metas));
                if !has_died(&received) {
                    return Poll::Ready(received);
                }
            }
            ready!(self.poll_next_binding(context));
            self.bind_again();
        }
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(self.place)
    }

    fn may_fragment(&self) -> bool {
        self.current_socket()
            .is_none_or(|socket| socket.may_fragment())
    }
}

fn has_died(received: &io::Result<usize>) -> bool {
    received
        .as_ref()
        .is_err_and(|problem| problem.kind() != ErrorKind::ConnectionReset)
}

#[derive(Debug)]
struct LastingPoller {
    socket: Arc<LastingSocket>,
    waiting_poller: Option<Pin<Box<dyn UdpPoller>>>,
}

impl UdpPoller for LastingPoller {
    fn poll_writable(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<io::Result<()>> {
        let waiting_poller = self.waiting_poller.take();
        let poller = waiting_poller.or_else(|| {
            let socket = self.socket.current_socket();
            socket.map(AsyncUdpSocket::create_io_poller)
        });
        let Some(mut poller) = poller else {
            return Poll::Ready(Ok(()));
        };

        let writable = poller.as_mut().poll_writable(context);
        if writable.is_pending() {
            self.waiting_poller = Some(poller);
        }
        writable
    }
}
