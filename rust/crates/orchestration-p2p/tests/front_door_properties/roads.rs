use std::io;
use std::net::SocketAddr;

use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};

use crate::crossing::{Crossing, Datagram, connect_to};

const LETTERS_UNTIL_REACHED: usize = 2;

pub struct DeafRoad {
    pub entrance: SocketAddr,
    pub lost_count: watch::Receiver<usize>,
}

pub struct MovingRoad {
    pub entrance: SocketAddr,
    moves: mpsc::Sender<UdpSocket>,
    home: SocketAddr,
}

impl MovingRoad {
    pub async fn build(home: SocketAddr) -> io::Result<Self> {
        let crossing = Crossing::open(home).await?;
        let entrance = crossing.entrance_place()?;
        let (moves, new_exits) = mpsc::channel(1);
        tokio::spawn(carry_through_changing_exits(crossing, new_exits));
        Ok(Self {
            entrance,
            moves,
            home,
        })
    }

    pub async fn move_on(&self) -> io::Result<()> {
        let new_exit = connect_to(self.home).await?;
        self.moves.send(new_exit).await.map_err(io::Error::other)
    }
}

async fn carry_through_changing_exits(
    mut crossing: Crossing,
    mut new_exits: mpsc::Receiver<UdpSocket>,
) -> io::Result<()> {
    loop {
        tokio::select! {
            datagram = crossing.next_datagram() => {
                crossing.carry(&datagram?).await?;
            }
            new_exit = new_exits.recv() => {
                let Some(new_exit) = new_exit else {
                    return Ok(());
                };
                crossing.exit = new_exit;
            }
        }
    }
}

pub async fn build_deaf_road(home: SocketAddr) -> io::Result<DeafRoad> {
    let crossing = Crossing::open(home).await?;
    let entrance = crossing.entrance_place()?;
    let (losing, lost_count) = watch::channel(0);
    tokio::spawn(carry_without_handshakes(crossing, losing));
    Ok(DeafRoad {
        entrance,
        lost_count,
    })
}

async fn carry_without_handshakes(
    mut crossing: Crossing,
    losing: watch::Sender<usize>,
) -> io::Result<()> {
    let mut answer_count = 0;
    loop {
        let datagram = crossing.next_datagram().await?;
        let is_answer = matches!(datagram, Datagram::Homeward(_));
        if is_answer && answer_count == LETTERS_UNTIL_REACHED {
            losing.send_modify(|count| *count += 1);
            continue;
        }
        crossing.carry(&datagram).await?;
        answer_count += usize::from(is_answer);
    }
}
