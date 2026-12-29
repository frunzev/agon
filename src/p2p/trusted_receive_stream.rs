use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use quinn::RecvStream;
use tokio::io::{AsyncRead, ReadBuf};

use crate::open_connections::OpenConnection;

#[derive(Debug)]
pub struct TrustedReceiveStream {
    receive_stream: RecvStream,
    connection: Arc<OpenConnection>,
}

impl TrustedReceiveStream {
    pub(crate) fn new(
        receive_stream: RecvStream,
        connection: Arc<OpenConnection>,
    ) -> Self {
        Self {
            receive_stream,
            connection,
        }
    }
}

impl AsyncRead for TrustedReceiveStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.connection.is_cut_off() {
            let problem = io::Error::from(io::ErrorKind::ConnectionAborted);
            return Poll::Ready(Err(problem));
        }
        AsyncRead::poll_read(
            Pin::new(&mut self.receive_stream),
            context,
            buffer,
        )
    }
}
