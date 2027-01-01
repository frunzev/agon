use std::collections::BTreeMap;
use std::sync::Mutex;

use agon_modules::tasks::{MOST_EVENTS_AT_ONCE, RunEvent, ServerError};

use crate::support::runner::support::hold;

const REFUSAL_REASON: &str = "the server is out of reach";

type EventRule = fn(&RunEvent) -> bool;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ServerCall {
    Heartbeat,
    Claim,
    CancellationCheck,
    MessageReading,
    FileSaving,
}

#[derive(Debug)]
pub struct ServerRefusals {
    remaining_refusals: Mutex<BTreeMap<ServerCall, usize>>,
    accepted_calls: Mutex<Vec<ServerCall>>,
    is_refused_event: EventRule,
}

impl ServerRefusals {
    pub fn none() -> Self {
        Self::of_events(|_event| false)
    }

    pub fn of_first_calls(call: ServerCall, refused_count: usize) -> Self {
        let remaining_refusals = BTreeMap::from([(call, refused_count)]);
        Self {
            remaining_refusals: Mutex::new(remaining_refusals),
            ..Self::none()
        }
    }

    pub fn of_events(is_refused_event: EventRule) -> Self {
        Self {
            remaining_refusals: Mutex::new(BTreeMap::new()),
            accepted_calls: Mutex::new(Vec::new()),
            is_refused_event,
        }
    }

    pub fn check_call(&self, call: ServerCall) -> Result<(), ServerError> {
        let mut remaining_refusals = hold(&self.remaining_refusals);
        let remaining = remaining_refusals.entry(call).or_default();
        if *remaining == 0 {
            hold(&self.accepted_calls).push(call);
            return Ok(());
        }
        *remaining -= 1;
        Err(refuse())
    }

    pub fn first_accepted_call(&self) -> Option<ServerCall> {
        hold(&self.accepted_calls).first().copied()
    }

    pub fn check_events(
        &self,
        events: &[RunEvent],
    ) -> Result<(), ServerError> {
        let is_too_much = events.len() > MOST_EVENTS_AT_ONCE;
        if is_too_much || events.iter().any(self.is_refused_event) {
            return Err(refuse());
        }
        Ok(())
    }
}

pub fn refuse() -> ServerError {
    ServerError {
        reason: REFUSAL_REASON.to_owned(),
    }
}
