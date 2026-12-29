use std::collections::BTreeSet;
use std::net::SocketAddr;

use crate::doorkeeper::Route;
use crate::doorkeeper::way_arrivals::ArrivingWays;
use crate::doorkeeper::way_proof::{Standing, WayProof};
use crate::sealed_datagram::{SECOND, SendTime};

pub(super) const WAY_LIMIT: usize = 8;
const CONFIRMED_WAY_LIMIT: usize = 3;
const TRIAL_TIME: SendTime = SECOND;
const PACKETS_ON_TRIAL: u8 = 4;
const CONFIRMATION_LIFETIME: SendTime = 6 * SECOND;
const PROOF_RENEWAL_AGE: SendTime = 10 * SECOND;
const PROOF_LIFETIME: SendTime = 20 * SECOND;

#[derive(Debug)]
struct Way {
    number: u8,
    proof: WayProof,
    proven_at: SendTime,
    trial_packets_left: u8,
    confirmed_at: Option<SendTime>,
}

impl Way {
    fn new(number: u8, proof: WayProof, now: SendTime) -> Self {
        Self {
            number,
            proof,
            proven_at: now,
            trial_packets_left: PACKETS_ON_TRIAL,
            confirmed_at: None,
        }
    }

    fn is_proven(&self, now: SendTime) -> bool {
        now.abs_diff(self.proven_at) <= PROOF_LIFETIME
    }

    fn is_confirmed(&self, now: SendTime) -> bool {
        let is_reported = self.confirmed_at.is_some_and(|confirmed_at| {
            now.abs_diff(confirmed_at) <= CONFIRMATION_LIFETIME
        });
        is_reported && self.is_proven(now)
    }

    fn is_among_best(
        &self,
        best_standing: Option<Standing>,
        now: SendTime,
    ) -> bool {
        best_standing.is_none_or(|best| {
            self.proof.standing() == best && self.is_confirmed(now)
        })
    }

    fn is_wanted(
        &self,
        best_standing: Option<Standing>,
        now: SendTime,
    ) -> bool {
        let is_on_trial = self.trial_packets_left > 0;
        self.is_proven(now)
            && (is_on_trial || self.is_among_best(best_standing, now))
    }

    fn is_settled(&self, now: SendTime) -> bool {
        let is_on_trial = now.abs_diff(self.proven_at) <= TRIAL_TIME;
        is_on_trial || self.is_confirmed(now)
    }
}

#[derive(Debug, Default)]
pub(super) struct Ways {
    latest_heard_last: Vec<Way>,
}

impl Ways {
    pub(super) fn best(&self) -> Option<Route> {
        let ways = self.latest_heard_last.iter();
        let best_way = ways.max_by_key(|way| {
            let is_promising =
                way.trial_packets_left > 0 || way.confirmed_at.is_some();
            is_promising.then_some(way.proof.standing())
        });
        best_way.map(|way| way.proof.route)
    }

    pub(super) fn use_courier(&self, now: SendTime) -> bool {
        let best_standing = self.best_confirmed_standing(now);
        self.latest_heard_last.iter().any(|way| {
            way.proof.standing() == Standing::Carried
                && way.is_wanted(best_standing, now)
        })
    }

    pub(super) fn list_places(&self) -> BTreeSet<SocketAddr> {
        let ways = self.latest_heard_last.iter();
        ways.map(|way| way.proof.route.remote).collect()
    }

    pub(super) fn choose_for_packet(
        &mut self,
        now: SendTime,
    ) -> Vec<(u8, Route)> {
        let best_standing = self.best_confirmed_standing(now);
        let mut chosen_ways = Vec::new();
        for way in &mut self.latest_heard_last {
            if !way.is_proven(now) {
                way.trial_packets_left = 0;
            }
            if way.is_wanted(best_standing, now) {
                chosen_ways.push((way.number, way.proof.route));
                way.trial_packets_left =
                    way.trial_packets_left.saturating_sub(1);
            }
        }
        chosen_ways
    }

    pub(super) fn list_aging(&self, now: SendTime) -> Vec<Route> {
        let best_standing = self.best_confirmed_standing(now);
        let mut aging_routes = Vec::new();
        for way in &self.latest_heard_last {
            let is_aging = now.abs_diff(way.proven_at) > PROOF_RENEWAL_AGE;
            if is_aging && way.is_among_best(best_standing, now) {
                aging_routes.push(way.proof.route);
            }
        }
        aging_routes
    }

    pub(super) fn note_heard(&mut self, route: Route, now: SendTime) -> bool {
        let Some(position) = self.find_way_along(route) else {
            return false;
        };
        let way = self.latest_heard_last.remove(position);
        let is_needless =
            self.best_confirmed_standing(now) > Some(way.proof.standing());
        let is_settled = way.is_settled(now) || is_needless;
        self.latest_heard_last.push(way);
        is_settled
    }

    pub(super) fn note_arriving(
        &mut self,
        arriving_ways: ArrivingWays,
        now: SendTime,
    ) {
        for way in &mut self.latest_heard_last {
            if !arriving_ways[usize::from(way.number)] {
                way.confirmed_at = None;
            }
        }

        for standing in Standing::ALL {
            let mut ways = Vec::new();
            for way in &mut self.latest_heard_last {
                let is_arriving = arriving_ways[usize::from(way.number)];
                let is_usable = is_arriving && way.is_proven(now);
                if way.proof.standing() == standing && is_usable {
                    ways.push(way);
                }
            }
            ways.sort_by_key(|way| !way.is_confirmed(now));
            for way in ways.into_iter().take(CONFIRMED_WAY_LIMIT) {
                way.confirmed_at = Some(now);
            }
        }
    }

    pub(super) fn add_proven(&mut self, proof: WayProof, now: SendTime) {
        if let Some(position) = self.find_way_along(proof.route) {
            let earlier = self.latest_heard_last.remove(position);
            let is_weaker = proof.standing() < earlier.proof.standing();
            let best_proof = if is_weaker { earlier.proof } else { proof };
            let mut way = Way::new(earlier.number, best_proof, now);
            way.confirmed_at = earlier.confirmed_at;
            self.latest_heard_last.push(way);
        } else if let Some(number) = self.free_number(proof.standing(), now) {
            let way = Way::new(number, proof, now);
            self.latest_heard_last.push(way);
        }
        self.date_no_proof_after(proof.answered_at);
    }

    pub(super) fn keep_only(
        &mut self,
        is_usable: impl Fn(SocketAddr) -> bool,
    ) {
        self.latest_heard_last
            .retain(|way| is_usable(way.proof.route.remote));
    }

    pub(super) fn forget_left_places(
        &mut self,
        current_places: &[SocketAddr],
        listed_at: SendTime,
    ) {
        self.latest_heard_last.retain(|way| {
            !way.proof.is_outdated_by(current_places, listed_at)
        });
    }

    fn date_no_proof_after(&mut self, answered_at: SendTime) {
        for way in &mut self.latest_heard_last {
            way.proof.answered_at = way.proof.answered_at.min(answered_at);
        }
    }

    fn free_number(
        &mut self,
        standing: Standing,
        now: SendTime,
    ) -> Option<u8> {
        let is_needless = self.best_confirmed_standing(now) > Some(standing);
        let ways = &mut self.latest_heard_last;
        let unused_number = (0_u8..)
            .take(WAY_LIMIT)
            .find(|number| ways.iter().all(|way| way.number != *number));
        if unused_number.is_some() {
            return unused_number;
        }
        if is_needless {
            return None;
        }

        let unconfirmed_ways = ways
            .iter()
            .enumerate()
            .filter(|(_, way)| !way.is_confirmed(now));
        let (position, _) = unconfirmed_ways
            .min_by_key(|(_, way)| (way.proof.standing(), way.proven_at))?;
        Some(ways.remove(position).number)
    }

    fn best_confirmed_standing(&self, now: SendTime) -> Option<Standing> {
        let ways = self.latest_heard_last.iter();
        let confirmed_ways = ways.filter(|way| way.is_confirmed(now));
        confirmed_ways.map(|way| way.proof.standing()).max()
    }

    fn find_way_along(&self, route: Route) -> Option<usize> {
        self.latest_heard_last
            .iter()
            .position(|way| way.proof.route == route)
    }
}
