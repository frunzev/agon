use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::agents::shared::AgentPlace;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceOffer {
    pub place: AgentPlace,
    pub problem: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChosenOffers {
    offers: Vec<AgentPlace>,
    accepts_danger: bool,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum StoredOffers {
    Chosen(ChosenOffers),
    BeforeTheSandbox(Vec<AgentPlace>),
    BeforeSeveralPlaces(AgentPlace),
}

impl ChosenOffers {
    #[must_use]
    pub fn choose(
        offers: &[AgentPlace],
        accepts_danger: bool,
    ) -> Option<Self> {
        let leaves_sandbox = offers.contains(&AgentPlace::LocalProcess);
        let is_refused = leaves_sandbox && !accepts_danger;
        (!is_refused).then(|| Self {
            offers: normalize_offers(offers),
            accepts_danger: leaves_sandbox,
        })
    }

    #[must_use]
    pub fn places(&self) -> &[AgentPlace] {
        &self.offers
    }
}

impl StoredOffers {
    pub(crate) fn into_offers(self) -> Vec<AgentPlace> {
        let accepted_offers = match self {
            Self::Chosen(chosen) => {
                ChosenOffers::choose(&chosen.offers, chosen.accepts_danger)
            }
            Self::BeforeTheSandbox(_) | Self::BeforeSeveralPlaces(_) => None,
        };
        accepted_offers
            .map_or_else(|| vec![AgentPlace::Container], |kept| kept.offers)
    }
}

#[must_use]
pub fn normalize_offers(offers: &[AgentPlace]) -> Vec<AgentPlace> {
    let distinct_offers: BTreeSet<AgentPlace> =
        offers.iter().copied().collect();
    distinct_offers.into_iter().collect()
}

#[must_use]
pub fn find_blocking_problem(offers: &[PlaceOffer]) -> Option<String> {
    let first_offer = offers.first()?;
    let nothing_runs = offers.iter().all(|offer| offer.problem.is_some());
    if !nothing_runs {
        return None;
    }
    first_offer.problem.clone()
}
