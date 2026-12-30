use std::net::SocketAddr;

use super::Inquiry;
use super::letter::Route;
use super::questions::Reason;
use super::steady_clock::Moment;
use crate::devices::shared::SendTime;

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
