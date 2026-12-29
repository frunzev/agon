use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use quinn::{ConnectionError, SendStream, StoppedError};
use tokio::io::AsyncReadExt;
use tokio::time::timeout;

use crate::frame_codec::{
    FrameError, FrameReader, MAXIMUM_FRAME_SIZE, MAXIMUM_REQUEST_SIZE,
    longest_carrying_time, write_frame,
};
use crate::link_encryption::UNREAD_BYTES_PER_STREAM;
use crate::peer_connection::PeerConnection;
use crate::peer_error::PeerError;
use crate::trusted_receive_stream::TrustedReceiveStream;

const LINK_GREETING: [u8; 4] = *b"link";
const CLOSING_LIMIT: Duration = Duration::from_secs(10);

#[derive(Debug)]
pub struct PeerLink {
    pub sender: PeerLinkSender,
    pub receiver: PeerLinkReceiver,
}

#[derive(Debug)]
pub struct PeerLinkSender {
    connection: PeerConnection,
    send_stream: SendStream,
    longest_payload: usize,
    latest_payload_length: usize,
    is_within_frame: bool,
}

#[derive(Debug)]
pub struct PeerLinkReceiver {
    connection: PeerConnection,
    frames: FrameReader<TrustedReceiveStream>,
}

impl PeerLink {
    pub(crate) async fn open(
        connection: PeerConnection,
    ) -> Result<Self, PeerError> {
        let stream = connection.open_stream().await?;
        let (receive_stream, mut send_stream) = stream.into_inner();
        send_stream.write_all(&LINK_GREETING).await?;
        Ok(Self {
            receiver: PeerLinkReceiver {
                connection: connection.clone(),
                frames: FrameReader::new(receive_stream, MAXIMUM_FRAME_SIZE),
            },
            sender: PeerLinkSender {
                connection,
                send_stream,
                longest_payload: MAXIMUM_REQUEST_SIZE,
                latest_payload_length: 0,
                is_within_frame: false,
            },
        })
    }

    pub(crate) async fn answer(
        connection: PeerConnection,
    ) -> Result<Self, PeerError> {
        let stream = connection.accept_stream().await?;
        let (mut receive_stream, send_stream) = stream.into_inner();
        let mut received_greeting = [0; LINK_GREETING.len()];
        receive_stream
            .read_exact(&mut received_greeting)
            .await
            .map_err(PeerError::Stream)?;
        if received_greeting != LINK_GREETING {
            return Err(PeerError::UnexpectedGreeting);
        }
        Ok(Self {
            receiver: PeerLinkReceiver {
                connection: connection.clone(),
                frames: FrameReader::new(receive_stream, MAXIMUM_REQUEST_SIZE),
            },
            sender: PeerLinkSender {
                connection,
                send_stream,
                longest_payload: MAXIMUM_FRAME_SIZE,
                latest_payload_length: 0,
                is_within_frame: false,
            },
        })
    }
}

impl PeerLinkSender {
    pub async fn send_frame(
        &mut self,
        payload: &[u8],
    ) -> Result<(), PeerError> {
        let payload_length = payload.len();
        if payload_length > self.longest_payload {
            return Err(FrameError::FrameTooLarge { payload_length }.into());
        }
        if self.is_within_frame {
            self.connection.cut_off();
            return Err(FrameError::BrokenOff.into());
        }

        self.is_within_frame = true;
        self.latest_payload_length = payload_length;
        let written = write_frame(&mut self.send_stream, payload).await;
        if matches!(written, Err(FrameError::NotTakenInTime)) {
            self.connection.cut_off();
        }
        written?;
        self.is_within_frame = false;
        Ok(())
    }

    #[must_use]
    pub fn remote_public_key(&self) -> [u8; ENDPOINT_PUBLIC_KEY_LENGTH] {
        self.connection.remote_public_key()
    }

    #[must_use]
    pub fn connection(&self) -> &PeerConnection {
        &self.connection
    }

    #[must_use]
    pub fn link_kind(&self) -> RunnerLink {
        self.connection.link_kind()
    }

    pub async fn close(mut self) -> Result<(), PeerError> {
        self.send_stream.finish()?;
        let unsent_length = self
            .latest_payload_length
            .min(UNREAD_BYTES_PER_STREAM as usize);
        let closing_limit =
            CLOSING_LIMIT + longest_carrying_time(unsent_length);
        let acknowledgement =
            timeout(closing_limit, self.send_stream.stopped()).await;
        self.connection.say_goodbye();
        match acknowledgement.map_err(|_| FrameError::NotTakenInTime)? {
            Ok(_)
            | Err(StoppedError::ConnectionLost(
                ConnectionError::ApplicationClosed(_) | ConnectionError::Reset,
            )) => Ok(()),
            Err(problem) => Err(PeerError::from(problem)),
        }
    }
}

impl PeerLinkReceiver {
    pub async fn wait_for_frame(&mut self) -> Result<(), PeerError> {
        let waited = self.frames.wait_for_frame().await;
        if waited.is_err() {
            self.connection.cut_off();
        }
        Ok(waited?)
    }

    pub async fn receive_frame(
        &mut self,
    ) -> Result<Option<Vec<u8>>, PeerError> {
        let received = self.frames.read_frame().await;
        if received.is_err() {
            self.connection.cut_off();
        }
        Ok(received?)
    }
}
