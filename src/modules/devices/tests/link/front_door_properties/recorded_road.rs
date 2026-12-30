use std::io;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::link::front_door_properties::crossing::{Crossing, Datagram};

#[derive(Clone, Debug, Default)]
pub struct Traffic {
    pub outward: Vec<u8>,
    pub homeward: Vec<u8>,
}

impl Traffic {
    fn record(&mut self, datagram: &Datagram) {
        match datagram {
            Datagram::Outward(words) => self.outward.extend(words),
            Datagram::Homeward(words) => self.homeward.extend(words),
        }
    }
}

type SharedTraffic = Arc<Mutex<Traffic>>;

pub struct RecordedRoad {
    pub entrance: SocketAddr,
    traffic: SharedTraffic,
}

impl RecordedRoad {
    pub async fn build(end: SocketAddr) -> io::Result<Self> {
        let crossing = Crossing::open(end).await?;
        let entrance = crossing.entrance_place()?;
        let traffic = SharedTraffic::default();
        tokio::spawn(carry_and_record(crossing, Arc::clone(&traffic)));
        Ok(Self { entrance, traffic })
    }

    pub fn traffic(&self) -> Traffic {
        lock_traffic(&self.traffic).clone()
    }
}

fn lock_traffic(traffic: &SharedTraffic) -> MutexGuard<'_, Traffic> {
    traffic.lock().unwrap_or_else(PoisonError::into_inner)
}

async fn carry_and_record(
    mut crossing: Crossing,
    traffic: SharedTraffic,
) -> io::Result<()> {
    loop {
        let datagram = crossing.next_datagram().await?;
        lock_traffic(&traffic).record(&datagram);
        crossing.carry(&datagram).await?;
    }
}
