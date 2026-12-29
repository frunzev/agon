use std::sync::Arc;

use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use quinn::{Connection, ConnectionError, RecvStream, SendStream};
use tokio::io::{Join, join};

use crate::door::Door;
use crate::door::way_search::keep_a_way_open;
use crate::link_encryption::read_remote_key;
use crate::open_connections::OpenConnection;
use crate::peer_error::PeerError;
use crate::trusted_receive_stream::TrustedReceiveStream;

pub type PeerStream = Join<TrustedReceiveStream, SendStream>;

#[derive(Clone, Debug)]
pub struct PeerConnection {
    open: Arc<OpenConnection>,
    door: Arc<Door>,
}

impl PeerConnection {
    pub(crate) fn new(
        connection: Connection,
        door: Arc<Door>,
    ) -> Result<Self, PeerError> {
        let remote_public_key = read_remote_key(&connection)?;
        let open =
            Arc::new(OpenConnection::new(connection, remote_public_key));
        door.admit(&open)?;
        tokio::spawn(keep_a_way_open(
            Arc::downgrade(&door),
            Arc::downgrade(&open),
        ));
        Ok(Self { open, door })
    }

    #[must_use]
    pub fn remote_public_key(&self) -> [u8; ENDPOINT_PUBLIC_KEY_LENGTH] {
        self.open.remote_public_key
    }

    pub async fn open_stream(&self) -> Result<PeerStream, PeerError> {
        let (send_stream, receive_stream) =
            self.open.connection.open_bi().await?;
        Ok(self.join_streams(receive_stream, send_stream))
    }

    pub async fn accept_stream(&self) -> Result<PeerStream, PeerError> {
        let (send_stream, receive_stream) =
            self.open.connection.accept_bi().await?;
        if self.is_closed_by_this_device() {
            return Err(ConnectionError::LocallyClosed.into());
        }
        Ok(self.join_streams(receive_stream, send_stream))
    }

    fn join_streams(
        &self,
        receive_stream: RecvStream,
        send_stream: SendStream,
    ) -> PeerStream {
        let connection = Arc::clone(&self.open);
        let trusted = TrustedReceiveStream::new(receive_stream, connection);
        join(trusted, send_stream)
    }

    #[must_use]
    pub fn link_kind(&self) -> RunnerLink {
        if self.is_closed() {
            return RunnerLink::Unreachable;
        }
        self.door.link_kind(&self.open.remote_public_key)
    }

    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.open.is_closed()
    }

    #[must_use]
    pub fn is_same_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.open, &other.open)
    }

    pub async fn closed(&self) {
        self.open.connection.closed().await;
    }

    pub fn cut_off(&self) {
        self.open.cut_off();
    }

    pub(crate) fn say_goodbye(&self) {
        self.open.say_goodbye();
    }

    pub(crate) fn is_closed_by_this_device(&self) -> bool {
        self.open.is_closed_by_this_device()
    }
}
