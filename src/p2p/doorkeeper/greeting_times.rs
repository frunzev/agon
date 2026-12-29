use std::collections::BTreeMap;

use crate::doorkeeper::packet_times::Freshness;
use crate::doorkeeper::{COPY_LIMIT, Route};
use crate::sealed_datagram::SendTime;

const REMEMBERED_GREETING_LIMIT: usize = 4096;
const UNEXPECTED_PLACES_PER_GREETING: usize = 3;

#[derive(Debug)]
struct Hearing {
    first_heard_at: SendTime,
    routes: Vec<Route>,
    unexpected_count: usize,
}

impl Hearing {
    fn new(now: SendTime) -> Self {
        Self {
            first_heard_at: now,
            routes: Vec::new(),
            unexpected_count: 0,
        }
    }

    fn add(&mut self, route: Route) -> Freshness {
        self.routes.push(route);
        if self.routes.len() == 1 {
            Freshness::Newest
        } else {
            Freshness::RecentCopy
        }
    }
}

#[derive(Debug, Default)]
pub(super) struct GreetingTimes {
    hearings: BTreeMap<SendTime, Hearing>,
}

impl GreetingTimes {
    pub(super) fn note_expected(
        &mut self,
        sent_at: SendTime,
        route: Route,
        now: SendTime,
    ) -> Freshness {
        self.find_open_hearing(sent_at, route, now)
            .map_or(Freshness::Late, |hearing| hearing.add(route))
    }

    pub(super) fn note_unexpected(
        &mut self,
        sent_at: SendTime,
        route: Route,
        now: SendTime,
    ) -> Freshness {
        let Some(hearing) = self.find_open_hearing(sent_at, route, now) else {
            return Freshness::Late;
        };
        if hearing.unexpected_count == UNEXPECTED_PLACES_PER_GREETING {
            return Freshness::Late;
        }
        hearing.unexpected_count += 1;
        hearing.add(route)
    }

    fn find_open_hearing(
        &mut self,
        sent_at: SendTime,
        route: Route,
        now: SendTime,
    ) -> Option<&mut Hearing> {
        self.hearings
            .entry(sent_at)
            .or_insert_with(|| Hearing::new(now));
        if self.hearings.len() > REMEMBERED_GREETING_LIMIT {
            self.hearings.pop_first();
        }

        let hearing = self.hearings.get_mut(&sent_at)?;
        let is_late = now.abs_diff(hearing.first_heard_at) > COPY_LIMIT;
        let is_known = hearing.routes.contains(&route);
        (!is_late && !is_known).then_some(hearing)
    }
}
