use orchestration_node::runner_bridge::ImageProbeOutcome;
use proptest::prelude::*;

pub fn any_probe_outcome() -> impl Strategy<Value = ImageProbeOutcome> {
    prop_oneof![
        Just(ImageProbeOutcome::Present),
        Just(ImageProbeOutcome::Missing),
        Just(ImageProbeOutcome::EngineStopped),
        "\\PC{1,20}".prop_map(ImageProbeOutcome::EngineFailed),
    ]
}
