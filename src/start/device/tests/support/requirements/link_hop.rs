use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::net::UdpSocket;
use tokio::task::JoinHandle;

use crate::support::error_description::describe;

const LARGEST_DATAGRAM: usize = 65_536;
const ALTERED_BITS: u8 = 0xff;

#[derive(Debug, Default)]
struct HopRecord {
    carried_bytes: Mutex<Vec<u8>>,
    dialer_address: Mutex<Option<SocketAddr>>,
    is_altering: AtomicBool,
    altered_datagrams: AtomicUsize,
}

impl HopRecord {
    fn keep(&self, datagram: &[u8]) {
        let mut carried = self
            .carried_bytes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        carried.extend_from_slice(datagram);
    }

    fn remember_dialer(&self, dialer: SocketAddr) {
        let mut remembered = self
            .dialer_address
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        *remembered = Some(dialer);
    }

    fn read_dialer(&self) -> Option<SocketAddr> {
        *self
            .dialer_address
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn alter_when_asked(&self, datagram: &mut [u8]) {
        if !self.is_altering.load(Ordering::SeqCst) {
            return;
        }
        if let Some(last_byte) = datagram.last_mut() {
            *last_byte ^= ALTERED_BITS;
            self.altered_datagrams.fetch_add(1, Ordering::SeqCst);
        }
    }
}

#[derive(Debug)]
pub struct LinkHop {
    pub address: SocketAddr,
    record: Arc<HopRecord>,
    forwarding: Vec<JoinHandle<()>>,
}

async fn bind_loopback_socket() -> Result<Arc<UdpSocket>, String> {
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
    let socket = UdpSocket::bind(loopback).await.map_err(describe)?;
    Ok(Arc::new(socket))
}

async fn forward_from_dialer(
    facing_dialer: Arc<UdpSocket>,
    facing_answerer: Arc<UdpSocket>,
    answerer: SocketAddr,
    record: Arc<HopRecord>,
) {
    let mut buffer = vec![0; LARGEST_DATAGRAM];
    while let Ok((length, dialer)) = facing_dialer.recv_from(&mut buffer).await
    {
        record.remember_dialer(dialer);
        let datagram = &mut buffer[..length];
        record.keep(datagram);
        record.alter_when_asked(datagram);
        let _forwarded = facing_answerer.send_to(datagram, answerer).await;
    }
}

async fn forward_from_answerer(
    facing_dialer: Arc<UdpSocket>,
    facing_answerer: Arc<UdpSocket>,
    record: Arc<HopRecord>,
) {
    let mut buffer = vec![0; LARGEST_DATAGRAM];
    while let Ok((length, _answerer)) =
        facing_answerer.recv_from(&mut buffer).await
    {
        let datagram = &buffer[..length];
        record.keep(datagram);
        if let Some(dialer) = record.read_dialer() {
            let _forwarded = facing_dialer.send_to(datagram, dialer).await;
        }
    }
}

impl LinkHop {
    pub async fn open(answerer: SocketAddr) -> Result<Self, String> {
        let facing_dialer = bind_loopback_socket().await?;
        let facing_answerer = bind_loopback_socket().await?;
        let address = facing_dialer.local_addr().map_err(describe)?;
        let record = Arc::new(HopRecord::default());
        let from_dialer = tokio::spawn(forward_from_dialer(
            Arc::clone(&facing_dialer),
            Arc::clone(&facing_answerer),
            answerer,
            Arc::clone(&record),
        ));
        let from_answerer = tokio::spawn(forward_from_answerer(
            facing_dialer,
            facing_answerer,
            Arc::clone(&record),
        ));
        Ok(Self {
            address,
            record,
            forwarding: vec![from_dialer, from_answerer],
        })
    }

    pub fn carried_bytes(&self) -> Vec<u8> {
        let carried = self
            .record
            .carried_bytes
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        carried.clone()
    }

    pub fn start_altering(&self) {
        self.record.is_altering.store(true, Ordering::SeqCst);
    }

    pub fn count_altered_datagrams(&self) -> usize {
        self.record.altered_datagrams.load(Ordering::SeqCst)
    }
}

impl Drop for LinkHop {
    fn drop(&mut self) {
        for forwarding in &self.forwarding {
            forwarding.abort();
        }
    }
}
