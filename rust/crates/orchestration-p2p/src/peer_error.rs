use std::time::SystemTimeError;

use orchestration_security::error::SecurityError;
use quinn::crypto::rustls::NoInitialCipherSuite;
use quinn::{
    ClosedStream, ConnectError, ConnectionError, StoppedError, WriteError,
};
use thiserror::Error;

use crate::frame_codec::FrameError;

#[derive(Debug, Error)]
pub enum PeerError {
    #[error("the public keys of the peer are not valid keys")]
    InvalidPublicKey,
    #[error("a device cannot be its own peer")]
    OwnAddress,
    #[error("the peer is not known to this device")]
    UnknownPeer,
    #[error("two listed peers have the same endpoint key")]
    RepeatedPeer,
    #[error("the peer did not answer at any of its addresses")]
    Unreachable,
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error("the link encryption could not be set up: {0}")]
    Encryption(#[from] rustls::Error),
    #[error("the link encryption lacks a needed cipher: {0}")]
    MissingCipher(#[from] NoInitialCipherSuite),
    #[error("the clock of this device is before 1970: {0}")]
    WrongClock(#[from] SystemTimeError),
    #[error("the network socket failed: {0}")]
    Socket(std::io::Error),
    #[error("the connection could not be started: {0}")]
    Connect(#[from] ConnectError),
    #[error("the connection failed: {0}")]
    Connection(#[from] ConnectionError),
    #[error("the link greeting could not be sent: {0}")]
    GreetingNotSent(#[from] WriteError),
    #[error("the peer opened the link with an unexpected greeting")]
    UnexpectedGreeting,
    #[error("the endpoint is closed")]
    EndpointClosed,
    #[error("another open endpoint already uses this key")]
    KeyInUse,
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error("the link was already finished: {0}")]
    AlreadyFinished(#[from] ClosedStream),
    #[error("the peer did not acknowledge the closing link: {0}")]
    CloseNotAcknowledged(#[from] StoppedError),
    #[error("the peer stream failed: {0}")]
    Stream(std::io::Error),
}
