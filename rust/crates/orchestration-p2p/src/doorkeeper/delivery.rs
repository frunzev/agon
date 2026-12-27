use std::net::SocketAddr;

use crate::doorkeeper::questions::Reason;
use crate::doorkeeper::steady_clock::Moment;
use crate::doorkeeper::{Inquiry, Route};
use crate::sealed_datagram::SendTime;

const LARGEST_GROWTH: usize = 2;

#[derive(Clone, Copy, Debug)]
pub(super) struct Delivery {
    pub(super) sender: SocketAddr,
    pub(super) route: Route,
    pub(super) datagram_length: usize,
    pub(super) sent_at: SendTime,
    pub(super) received_at: Moment,
}

impl Delivery {
    pub(super) fn inquire(&self, reason: Reason) -> Inquiry {
        Inquiry {
            inner_address: self.sender,
            route: self.route,
            reason,
            longest_letter: self.datagram_length,
            unanswered_challenge: None,
        }
    }

    pub(super) fn inquire_at_length(&self, reason: Reason) -> Inquiry {
        Inquiry {
            longest_letter: LARGEST_GROWTH * self.datagram_length,
            ..self.inquire(reason)
        }
    }
}
