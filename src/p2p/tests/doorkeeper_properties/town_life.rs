use std::collections::BTreeSet;
use std::net::{Ipv4Addr, SocketAddr};
use std::ops::Range;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::sealed_datagram::SendTime;
use proptest::prelude::*;

use crate::post_town::{Gang, HOME, LAPTOP, PostTown, Resident, Roads};
use crate::station::{MILLISECOND, MINUTE, SECOND, Station, any_place, pair};

pub const PACKET_PAUSE: SendTime = 50 * MILLISECOND;
pub const PACKETS_PER_CALL: SendTime = 10;
const CALL_COUNT: SendTime = 6;
const PACKET_COUNT: SendTime = 200;
const CHANGE_AT: SendTime = 100;
const SETTLED_PACKETS: Range<SendTime> = 50..95;
const LARGEST_CLOCK_JUMP: SendTime = 4 * MINUTE;

pub type LaptopHome = [SocketAddr; 2];

#[derive(Clone, Copy, Debug)]
pub struct Change {
    restarted: Option<usize>,
    new_laptop_home: Option<LaptopHome>,
    clock_jump: SendTime,
}

impl Change {
    pub fn makes_home_forget_a_slower_clock(&self) -> bool {
        self.restarted == Some(HOME) && self.clock_jump > 0
    }
}

pub fn any_open_home() -> impl Strategy<Value = LaptopHome> {
    any_place().prop_map(|place| [place, place])
}

pub fn any_translated_home() -> impl Strategy<Value = LaptopHome> {
    (any_place(), any::<[u8; 3]>(), 1_u16..).prop_map(
        |(outer_place, [second, third, fourth], port)| {
            let inner_ip = Ipv4Addr::new(10, second, third, fourth);
            [outer_place, SocketAddr::from((inner_ip, port))]
        },
    )
}

prop_compose! {
    pub fn any_change(any_home: impl Strategy<Value = LaptopHome>)(
        restarted in prop::option::of(prop_oneof![Just(LAPTOP), Just(HOME)]),
        new_laptop_home in prop::option::of(any_home),
        clock_jump in prop_oneof![Just(0), 0..LARGEST_CLOCK_JUMP],
    ) -> Change {
        Change { restarted, new_laptop_home, clock_jump }
    }
}

prop_compose! {
    pub fn any_gang(most_places: usize)(
        places in prop::collection::btree_set(any_place(), 1..=most_places),
        copies_per_letter in 1..24_usize,
        relays_letters in any::<bool>(),
        forwarding_pause in prop::option::of(0..SECOND),
    ) -> Gang {
        Gang {
            places: Vec::from_iter(places),
            copies_per_letter,
            relays_letters,
            forwarding_pause,
        }
    }
}

pub fn any_roads() -> impl Strategy<Value = Roads> {
    [1..150_u64, 0..40_u64, 0..40_u64].prop_map(|delays| {
        let [straight, home_to_thief, thief_to_laptop] =
            delays.map(|delay| delay * MILLISECOND);
        Roads {
            straight,
            home_to_thief,
            thief_to_laptop,
        }
    })
}

pub fn build_town(
    secrets: &[EndpointSecret; 2],
    laptop_home: LaptopHome,
    home_place: SocketAddr,
    roads: Roads,
) -> Result<PostTown, PeerError> {
    let [outer_place, inner_place] = laptop_home;
    let mut laptop = Station::new(&secrets[LAPTOP], outer_place);
    let mut home = Station::new(&secrets[HOME], home_place);
    pair(&mut laptop, &mut home)?;
    let mut laptop = Resident::new(laptop, vec![outer_place]);
    laptop.move_behind_translator(outer_place, inner_place);
    let home = Resident::new(home, vec![home_place]);
    Ok(PostTown::new([laptop, home], roads))
}

fn change_town(
    town: &mut PostTown,
    change: Change,
    secrets: &[EndpointSecret; 2],
    now: SendTime,
) -> Result<(), PeerError> {
    town.residents[HOME].ahead += change.clock_jump;
    if let Some([outer_place, inner_place]) = change.new_laptop_home {
        town.residents[LAPTOP]
            .move_behind_translator(outer_place, inner_place);
    }
    if let Some(who) = change.restarted {
        restart(town, who, &secrets[who], now)?;
    }
    Ok(())
}

pub fn restart(
    town: &mut PostTown,
    who: usize,
    secret: &EndpointSecret,
    now: SendTime,
) -> Result<(), PeerError> {
    let other_address = town.residents[1 - who].station.address.clone();
    let resident = &mut town.residents[who];
    let opened_at = now + resident.ahead;
    let place = resident.places[0];
    resident.station = Station::open_at(secret, place, opened_at);
    resident.station.doorkeeper.remember(&other_address)
}

pub fn require_all_heard(
    town: &PostTown,
    said: &BTreeSet<SendTime>,
) -> Result<(), TestCaseError> {
    for reader in [LAPTOP, HOME] {
        let unheard = town.list_unheard(reader, said);
        prop_assert!(unheard.is_empty(), "{}: {:?}", reader, unheard);
    }
    Ok(())
}

pub fn live_through(
    town: &mut PostTown,
    change: Change,
    secrets: &[EndpointSecret; 2],
    start: SendTime,
) -> Result<BTreeSet<SendTime>, PeerError> {
    let mut settled_words = BTreeSet::new();
    for packet_number in 0..PACKET_COUNT {
        let now = start + packet_number * PACKET_PAUSE;
        town.deliver_until(now)?;
        if packet_number == CHANGE_AT {
            change_town(town, change, secrets, now)?;
        }

        let since_change = packet_number % CHANGE_AT;
        let is_calling = since_change < CALL_COUNT * PACKETS_PER_CALL;
        if is_calling && since_change.is_multiple_of(PACKETS_PER_CALL) {
            town.call(LAPTOP, now)?;
        }
        town.talk(LAPTOP, now)?;
        town.talk(HOME, now)?;
        if SETTLED_PACKETS.contains(&since_change) {
            settled_words.insert(now);
        }
    }
    town.deliver_until(SendTime::MAX)?;
    Ok(settled_words)
}
