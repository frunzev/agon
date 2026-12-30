use std::net::SocketAddr;

use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub remote: SocketAddr,
    pub local: Option<SocketAddr>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub route: Route,
    pub datagram: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Arrival {
    Ignored,
    Packet {
        from: SocketAddr,
        contents: Vec<u8>,
        question: Option<Letter>,
    },
    Replies(Vec<Letter>),
    Reached {
        endpoint_public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
        answer: Option<Letter>,
    },
}
