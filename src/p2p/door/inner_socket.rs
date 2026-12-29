use std::io::{self, IoSliceMut};
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::{Arc, PoisonError};
use std::task::{Context, Poll, ready};

use quinn::udp::{RecvMeta, Transmit};
use quinn::{AsyncUdpSocket, UdpPoller};

use super::{Door, InnerPacket};
use crate::inner_address::inner_address_of;
use crate::sealed_datagram::read_clock;

impl AsyncUdpSocket for Door {
    fn create_io_poller(self: Arc<Self>) -> Pin<Box<dyn UdpPoller>> {
        self.way_out.socket().create_poller()
    }

    fn try_send(&self, transmit: &Transmit<'_>) -> io::Result<()> {
        let now = read_clock().map_err(io::Error::other)?;
        let letters = self
            .doorkeeper()
            .send_packet(transmit.destination, transmit.contents, now)
            .map_err(io::Error::other)?;
        for letter in &letters {
            self.send(letter)?;
        }
        Ok(())
    }

    fn poll_recv(
        &self,
        context: &mut Context<'_>,
        buffers: &mut [IoSliceMut<'_>],
        metas: &mut [RecvMeta],
    ) -> Poll<io::Result<usize>> {
        let mut received = Vec::with_capacity(buffers.len());
        let mut packets =
            self.packets.lock().unwrap_or_else(PoisonError::into_inner);
        let received_count = ready!(packets.poll_recv_many(
            context,
            &mut received,
            buffers.len()
        ));
        if received_count == 0 {
            return Poll::Ready(Err(io::ErrorKind::NotConnected.into()));
        }

        for ((packet, buffer), meta) in received.iter().zip(buffers).zip(metas)
        {
            *meta = hand_over(packet, buffer);
        }
        Poll::Ready(Ok(received_count))
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(inner_address_of(&self.endpoint_public_key))
    }

    fn may_fragment(&self) -> bool {
        self.way_out.socket().may_fragment()
    }
}

fn hand_over(packet: &InnerPacket, buffer: &mut [u8]) -> RecvMeta {
    let length = packet.contents.len().min(buffer.len());
    buffer[..length].copy_from_slice(&packet.contents[..length]);
    RecvMeta {
        addr: packet.from,
        len: length,
        stride: length,
        ecn: None,
        dst_ip: None,
    }
}
