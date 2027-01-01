use std::cell::RefCell;

use agon_modules::agents::{
    SandboxReadiness, SandboxSettings, check_offers, describe_sandbox_problem,
    find_blocking_problem, find_settings_place,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::choose_agent::device::runner_host_properties::sandbox_setup_properties::any_readiness;
use crate::support::runner_bridge_properties::runner_settings_samples::sandbox_strategy;

const MOST_SANDBOXES: usize = 6;

fn answer_with(
    outcome: &SandboxReadiness,
) -> impl Fn(&str) -> SandboxReadiness {
    move |_image: &str| outcome.clone()
}

proptest! {
    #[test]
    fn test_check_offers_property_one_offer_per_sandbox_in_order(
        sandboxes in vec(sandbox_strategy(), 0..MOST_SANDBOXES),
        outcome in any_readiness(),
    ) {
        let offers = check_offers(&sandboxes, answer_with(&outcome));

        prop_assert_eq!(offers.len(), sandboxes.len());
        for (offer, sandbox) in offers.iter().zip(&sandboxes) {
            prop_assert_eq!(offer.place, find_settings_place(sandbox));
            let expected =
                describe_sandbox_problem(sandbox, &answer_with(&outcome));
            prop_assert_eq!(&offer.problem, &expected);
        }
    }

    #[test]
    fn test_check_offers_property_agrees_with_find_blocking_problem(
        sandboxes in vec(sandbox_strategy(), 1..MOST_SANDBOXES),
        outcome in any_readiness(),
    ) {
        let offers = check_offers(&sandboxes, answer_with(&outcome));

        let blocking = find_blocking_problem(&offers);

        let nothing_works = offers.iter().all(|offer| offer.problem.is_some());
        prop_assert_eq!(blocking.is_some(), nothing_works);
        if nothing_works {
            prop_assert_eq!(blocking, offers[0].problem.clone());
        }
        let has_local = sandboxes.contains(&SandboxSettings::LocalProcess);
        if has_local {
            prop_assert_eq!(find_blocking_problem(&offers), None);
        }
    }

    #[test]
    fn test_check_offers_property_probes_each_container_once_by_its_image(
        sandboxes in vec(sandbox_strategy(), 0..MOST_SANDBOXES),
    ) {
        let probed_images = RefCell::new(Vec::new());
        let recording_probe = |image: &str| {
            probed_images.borrow_mut().push(image.to_owned());
            SandboxReadiness::Ready
        };

        let offers = check_offers(&sandboxes, recording_probe);

        let mut expected_images = Vec::new();
        for sandbox in &sandboxes {
            if let SandboxSettings::Container { image, .. } = sandbox {
                expected_images.push(image.clone());
            }
        }
        prop_assert_eq!(probed_images.into_inner(), expected_images);
        for offer in &offers {
            prop_assert_eq!(&offer.problem, &None);
        }
    }
}
