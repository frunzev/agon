use super::agent_placing::find_settings_place;
use super::image_check::{SandboxReadiness, describe_sandbox_problem};
use super::place_offers::PlaceOffer;
use crate::agents::shared::SandboxSettings;

pub fn check_offers(
    sandboxes: &[SandboxSettings],
    probe: impl Fn(&str) -> SandboxReadiness,
) -> Vec<PlaceOffer> {
    let mut checked_offers = Vec::new();
    for sandbox in sandboxes {
        checked_offers.push(PlaceOffer {
            place: find_settings_place(sandbox),
            problem: describe_sandbox_problem(sandbox, &probe),
        });
    }
    checked_offers
}
