use std::net::SocketAddr;

use crate::doorkeeper::Route;
use crate::sealed_datagram::SendTime;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Standing {
    Translated,
    TruePlace,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct WayProof {
    pub(super) route: Route,
    pub(super) peer_place: Option<SocketAddr>,
    pub(super) answered_at: SendTime,
}

impl WayProof {
    pub(super) fn standing(&self) -> Standing {
        if self.peer_place == Some(self.route.remote) {
            Standing::TruePlace
        } else {
            Standing::Translated
        }
    }

    pub(super) fn is_outdated_by(
        &self,
        current_places: &[SocketAddr],
        listed_at: SendTime,
    ) -> bool {
        let has_left = self
            .peer_place
            .is_some_and(|place| !current_places.contains(&place));
        has_left && self.answered_at < listed_at
    }
}
