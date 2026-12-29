use std::future::pending;
use std::net::SocketAddr;
use std::time::Duration;

use futures_util::StreamExt;
use futures_util::stream::FuturesUnordered;
use iroh::endpoint::{Connection, RecvStream, VarInt};
use tokio::sync::{Notify, mpsc};
use tokio::time::timeout;

use crate::doorkeeper::LARGEST_DATAGRAM;

const QUIET_LIMIT: Duration = Duration::from_secs(60);
const RIDE_OVER_CODE: VarInt = VarInt::from_u32(0);
const NO_REASON: &[u8] = b"";

#[derive(Debug)]
pub(crate) struct CourierArrival {
    pub(crate) place: SocketAddr,
    pub(crate) datagram: Vec<u8>,
}

pub(crate) async fn ride(
    connection: Connection,
    letters: mpsc::Receiver<Vec<u8>>,
    place: SocketAddr,
    arrivals: &mpsc::Sender<CourierArrival>,
) {
    let usage = Notify::new();
    tokio::select! {
        () = carry_away(&connection, letters, &usage) => {}
        () = bring_home(&connection, place, arrivals, &usage) => {}
        () = fall_quiet(&usage) => {}
    }
    connection.close(RIDE_OVER_CODE, NO_REASON);
}

async fn carry_away(
    connection: &Connection,
    mut letters: mpsc::Receiver<Vec<u8>>,
    usage: &Notify,
) {
    while let Some(letter) = letters.recv().await {
        usage.notify_one();
        if hand_over(connection, &letter).await.is_none() {
            return;
        }
    }
    // A newer ride carries the letters now; this one may still bring some.
    pending::<()>().await;
}

// Each letter has a stream of its own, so a lost one holds up no other.
async fn hand_over(connection: &Connection, letter: &[u8]) -> Option<()> {
    let mut stream = connection.open_uni().await.ok()?;
    stream.write_all(letter).await.ok()?;
    stream.finish().ok()
}

async fn bring_home(
    connection: &Connection,
    place: SocketAddr,
    arrivals: &mpsc::Sender<CourierArrival>,
    usage: &Notify,
) {
    let mut arriving_letters = FuturesUnordered::new();
    loop {
        tokio::select! {
            stream = connection.accept_uni() => {
                let Ok(stream) = stream else {
                    return;
                };
                arriving_letters.push(read_letter(stream));
            }
            Some(letter) = arriving_letters.next() => {
                usage.notify_one();
                if let Some(datagram) = letter {
                    let arrival = CourierArrival { place, datagram };
                    let _is_waiting = arrivals.try_send(arrival);
                }
            }
        }
    }
}

async fn read_letter(mut stream: RecvStream) -> Option<Vec<u8>> {
    stream.read_to_end(LARGEST_DATAGRAM).await.ok()
}

async fn fall_quiet(usage: &Notify) {
    while timeout(QUIET_LIMIT, usage.notified()).await.is_ok() {}
}
