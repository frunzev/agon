use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use proptest::prelude::*;
use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use crate::link::front_door_properties::crossing::{
    Crossing, Datagram, connect_to,
};

const LETTERS_UNTIL_REACHED: usize = 2;

#[derive(Clone, Copy, Debug)]
pub enum Loss {
    Outward,
    Homeward,
    BothWays,
}

impl Loss {
    fn swallows(self, datagram: &Datagram) -> bool {
        match self {
            Self::Outward => matches!(datagram, Datagram::Outward(_)),
            Self::Homeward => matches!(datagram, Datagram::Homeward(_)),
            Self::BothWays => true,
        }
    }
}

pub fn any_loss() -> impl Strategy<Value = Loss> {
    prop_oneof![
        Just(Loss::Outward),
        Just(Loss::Homeward),
        Just(Loss::BothWays),
    ]
}

pub struct BreakableRoad {
    pub entrance: SocketAddr,
    pub damage: watch::Sender<Option<Loss>>,
}

impl BreakableRoad {
    pub async fn build(home: SocketAddr) -> io::Result<Self> {
        let crossing = Crossing::open(home).await?;
        let entrance = crossing.entrance_place()?;
        let (damage, seen_damage) = watch::channel(None);
        tokio::spawn(carry_what_is_left(crossing, seen_damage));
        Ok(Self { entrance, damage })
    }
}

async fn carry_what_is_left(
    mut crossing: Crossing,
    damage: watch::Receiver<Option<Loss>>,
) -> io::Result<()> {
    loop {
        let datagram = crossing.next_datagram().await?;
        let loss = *damage.borrow();
        if !loss.is_some_and(|loss| loss.swallows(&datagram)) {
            crossing.carry(&datagram).await?;
        }
    }
}

pub async fn build_slow_road(
    home: SocketAddr,
    bytes_per_second: u32,
) -> io::Result<SocketAddr> {
    let crossing = Crossing::open(home).await?;
    let entrance = crossing.entrance_place()?;
    tokio::spawn(carry_slowly_home(crossing, bytes_per_second));
    Ok(entrance)
}

async fn carry_slowly_home(
    mut crossing: Crossing,
    bytes_per_second: u32,
) -> io::Result<()> {
    let mut free_at = Instant::now();
    loop {
        let datagram = crossing.next_datagram().await?;
        if let Datagram::Homeward(words) = &datagram {
            let length = u32::try_from(words.len()).unwrap_or(u32::MAX);
            sleep_until(free_at).await;
            let carrying_time =
                Duration::from_secs(1) * length / bytes_per_second;
            free_at = free_at.max(Instant::now()) + carrying_time;
        }
        crossing.carry(&datagram).await?;
    }
}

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

pub async fn build_deaf_road(
    home: SocketAddr,
    loss: Loss,
) -> io::Result<DeafRoad> {
    let crossing = Crossing::open(home).await?;
    let entrance = crossing.entrance_place()?;
    let (losing, lost_count) = watch::channel(0);
    tokio::spawn(carry_without_handshakes(crossing, loss, losing));
    Ok(DeafRoad {
        entrance,
        lost_count,
    })
}

async fn carry_without_handshakes(
    mut crossing: Crossing,
    loss: Loss,
    losing: watch::Sender<usize>,
) -> io::Result<()> {
    let mut answer_count = 0;
    loop {
        let datagram = crossing.next_datagram().await?;
        let is_answer = matches!(datagram, Datagram::Homeward(_));
        let is_reached = answer_count == LETTERS_UNTIL_REACHED;
        if is_reached && loss.swallows(&datagram) {
            losing.send_modify(|count| *count += 1);
            continue;
        }
        crossing.carry(&datagram).await?;
        answer_count += usize::from(is_answer && !is_reached);
    }
}
