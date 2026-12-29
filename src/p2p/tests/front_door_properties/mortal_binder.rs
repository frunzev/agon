use std::collections::VecDeque;
use std::io::{self, ErrorKind, IoSliceMut};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, ready};

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::lasting_socket::{LastingSocket, SocketBinder};
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;
use orchestration_p2p::system_socket::SystemBinder;
use quinn::udp::{RecvMeta, Transmit};
use quinn::{AsyncUdpSocket, UdpPoller};

use crate::relay_post::RelayPost;
use crate::town::Machine;

pub const DEAD_AT_ONCE: Fate = Fate::HearsLetters(0);
pub const LIVES_ON: Fate = Fate::HearsLetters(u32::MAX);

#[derive(Clone, Copy, Debug)]
pub enum Fate {
    Refused,
    HearsLetters(u32),
}

#[derive(Debug)]
pub struct MortalBinder {
    next_fates: Mutex<VecDeque<Fate>>,
    last_fate: Fate,
    failure: ErrorKind,
    bind_count: AtomicU32,
}

impl MortalBinder {
    pub fn new(
        next_fates: Vec<Fate>,
        last_fate: Fate,
        failure: ErrorKind,
    ) -> Self {
        Self {
            next_fates: Mutex::new(next_fates.into()),
            last_fate,
            failure,
            bind_count: AtomicU32::new(0),
        }
    }

    pub fn bind_count(&self) -> u32 {
        self.bind_count.load(Ordering::SeqCst)
    }

    fn choose_fate(&self) -> Fate {
        let mut next_fates = self
            .next_fates
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        next_fates.pop_front().unwrap_or(self.last_fate)
    }
}

impl SocketBinder for MortalBinder {
    fn bind(&self, place: SocketAddr) -> io::Result<Arc<dyn AsyncUdpSocket>> {
        self.bind_count.fetch_add(1, Ordering::SeqCst);
        let Fate::HearsLetters(letter_count) = self.choose_fate() else {
            return Err(self.failure.into());
        };
        Ok(Arc::new(MortalSocket {
            socket: SystemBinder.bind(place)?,
            letters_left: AtomicU32::new(letter_count),
            failure: self.failure,
        }))
    }
}

#[derive(Debug)]
struct MortalSocket {
    socket: Arc<dyn AsyncUdpSocket>,
    letters_left: AtomicU32,
    failure: ErrorKind,
}

impl MortalSocket {
    fn is_dead(&self) -> bool {
        self.letters_left.load(Ordering::SeqCst) == 0
    }
}

impl AsyncUdpSocket for MortalSocket {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        Arc::clone(&self.socket).create_io_poller()
    }

    fn poll_recv(
        &self,
        context: &mut Context<'_>,
        buffers: &mut [IoSliceMut<'_>],
        metas: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        if self.is_dead() {
            return Poll::Ready(Err(self.failure.into()));
        }
        let received = ready!(self.socket.poll_recv(context, buffers, metas));
        self.letters_left.fetch_sub(1, Ordering::SeqCst);
        Poll::Ready(received)
    }

    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        if self.is_dead() {
            return Ok(());
        }
        self.socket.try_send(transmit)
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

pub fn open_mortal_machine(
    secret: &EndpointSecret,
    place: SocketAddr,
    binder: MortalBinder,
    surroundings: Surroundings,
    post: Option<&RelayPost>,
) -> Result<Machine, PeerError> {
    let socket = LastingSocket::open(Arc::new(binder), place)
        .map_err(PeerError::Socket)?;
    let front_door = FrontDoor::open_on(Arc::new(socket), surroundings)?;
    if let Some(post) = post {
        front_door.send_couriers_through(post.relays.clone());
    }
    Machine::open_behind(front_door, secret)
}
