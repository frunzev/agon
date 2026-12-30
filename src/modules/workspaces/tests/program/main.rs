#![allow(clippy::expect_used, clippy::unused_async_trait_impl)]
#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;

#[path = "../../features/choose_devices/tests/mod.rs"]
mod choose_devices;
#[path = "../../features/create_workspace/tests/mod.rs"]
mod create_workspace;
#[path = "../device/mod.rs"]
mod device;
#[path = "../made_up_account/mod.rs"]
mod made_up_account;
#[path = "../made_up_device/mod.rs"]
mod made_up_device;
#[path = "../policy_properties.rs"]
mod policy_properties;
