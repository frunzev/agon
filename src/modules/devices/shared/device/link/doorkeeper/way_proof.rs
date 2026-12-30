use std::net::SocketAddr;

use super::letter::Route;
use crate::devices::shared::{SendTime, is_courier_place};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Standing {
    Carried,
    Translated,
    TruePlace,
}

impl Standing {
    pub(super) const ALL: [Self; 3] =
        [Self::Carried, Self::Translated, Self::TruePlace];
}

#[derive(Clone, Copy, Debug)]
pub struct WayProof {
    pub(super) route: Route,
    pub(super) peer_place: Option<SocketAddr>,
    pub(super) answered_at: SendTime,
}

impl WayProof {
    pub(super) fn standing(&self) -> Standing {
        if is_courier_place(self.route.remote) {
            Standing::Carried
        } else if self.peer_place == Some(self.route.remote) {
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
