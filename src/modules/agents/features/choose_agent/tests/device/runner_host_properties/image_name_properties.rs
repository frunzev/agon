use std::cell::RefCell;

use agon_modules::agents::{
    SandboxReadiness, SandboxSettings, describe_sandbox_problem,
    ensure_valid_image,
};
use proptest::prelude::*;

use crate::choose_agent::device::runner_host_properties::sandbox_setup_properties::any_readiness;

const VALID_IMAGE_PATTERN: &str = "[a-z][a-z0-9./-]{0,20}:[a-z0-9.]{1,8}";

fn refused_image() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "-[a-z-]{0,12}",
        "[a-z]{0,6}[ \\t\\n\u{a0}\u{3000}][a-z:]{0,6}",
    ]
}

fn any_image_text() -> impl Strategy<Value = String> {
    prop_oneof![VALID_IMAGE_PATTERN, refused_image(), "\\PC{0,16}"]
}

fn probe_and_record(
    image: &str,
    readiness: &SandboxReadiness,
) -> (Option<String>, Vec<String>) {
    let probed_images = RefCell::new(Vec::new());
    let sandbox = SandboxSettings::Container {
        image: image.to_owned(),
        allowed_hosts: Vec::new(),
    };
    let problem = describe_sandbox_problem(&sandbox, &|probed_image: &str| {
        probed_images.borrow_mut().push(probed_image.to_owned());
        readiness.clone()
    });
    (problem, probed_images.into_inner())
}

proptest! {
    #[test]
    fn test_describe_sandbox_problem_property_refused_names_are_not_probed(
        image in refused_image(),
        readiness in any_readiness(),
    ) {
        let (problem, probed_images) = probe_and_record(&image, &readiness);

        let problem = problem.unwrap_or_default();
        prop_assert!(problem.contains(&format!("{image:?}")), "{}", problem);
        prop_assert!(probed_images.is_empty(), "{:?}", probed_images);
    }

    #[test]
    fn test_describe_sandbox_problem_property_agrees_with_the_name_rule(
        image in any_image_text(),
    ) {
        let (problem, _probed_images) =
            probe_and_record(&image, &SandboxReadiness::Ready);

        let is_accepted = ensure_valid_image(&image).is_ok();
        prop_assert_eq!(problem.is_none(), is_accepted);
    }

    #[test]
    fn test_describe_sandbox_problem_property_a_good_name_is_probed_once(
        image in VALID_IMAGE_PATTERN,
        readiness in any_readiness(),
    ) {
        let (_problem, probed_images) = probe_and_record(&image, &readiness);

        prop_assert_eq!(probed_images, vec![image]);
    }
}
