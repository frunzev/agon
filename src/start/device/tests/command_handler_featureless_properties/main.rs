#![cfg(not(any(feature = "runner", feature = "app-server")))]
#[allow(dead_code)]
#[path = "shared_support/mod.rs"]
mod support;

mod featureless_node;
mod hosting_refusal_properties;
mod own_copy_properties;
mod runner_refusal_properties;
mod work_command_featureless_properties;
