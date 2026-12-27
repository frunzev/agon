use std::convert::Infallible;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use axum::body::Bytes;
use http_body::{Body as HttpBody, Frame, SizeHint};
use tokio::time::{Sleep, sleep};

const FILLER: u8 = b' ';

#[derive(Debug, Default)]
pub struct UploadWatch {
    begun: AtomicUsize,
    open: AtomicUsize,
}

impl UploadWatch {
    pub fn count_begun(&self) -> usize {
        self.begun.load(Ordering::SeqCst)
    }

    pub fn count_open(&self) -> usize {
        self.open.load(Ordering::SeqCst)
    }
}

pub struct UploadBody {
    unsent_length: usize,
    piece_length: usize,
    pause: Duration,
    is_length_hidden: bool,
    next_piece: Option<Pin<Box<Sleep>>>,
    watch: Arc<UploadWatch>,
}

impl UploadBody {
    pub fn new(
        length: usize,
        piece_length: usize,
        pause: Duration,
        watch: &Arc<UploadWatch>,
    ) -> Self {
        Self {
            unsent_length: length,
            piece_length,
            pause,
            is_length_hidden: false,
            next_piece: None,
            watch: Arc::clone(watch),
        }
    }

    pub fn arriving_at_once(length: usize, watch: &Arc<UploadWatch>) -> Self {
        Self::new(length, length, Duration::ZERO, watch)
    }

    pub fn hide_length(mut self) -> Self {
        self.is_length_hidden = true;
        self
    }

    pub fn content(&self) -> Vec<u8> {
        vec![FILLER; self.unsent_length]
    }

    fn begin(&self) -> Pin<Box<Sleep>> {
        self.watch.begun.fetch_add(1, Ordering::SeqCst);
        self.watch.open.fetch_add(1, Ordering::SeqCst);
        Box::pin(sleep(self.pause))
    }
}

impl Drop for UploadBody {
    fn drop(&mut self) {
        if self.next_piece.is_some() {
            self.watch.open.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

impl HttpBody for UploadBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        let mut next_piece = match self.next_piece.take() {
            Some(next_piece) => next_piece,
            None => self.begin(),
        };
        let is_ready = next_piece.as_mut().poll(context);
        self.next_piece = Some(next_piece);
        ready!(is_ready);

        if self.unsent_length == 0 {
            return Poll::Ready(None);
        }
        let piece_length = self.piece_length.min(self.unsent_length);
        self.unsent_length -= piece_length;
        self.next_piece = Some(Box::pin(sleep(self.pause)));
        let piece = Bytes::from(vec![FILLER; piece_length]);
        Poll::Ready(Some(Ok(Frame::data(piece))))
    }

    fn size_hint(&self) -> SizeHint {
        if self.is_length_hidden {
            return SizeHint::default();
        }
        SizeHint::with_exact(self.unsent_length as u64)
    }
}
