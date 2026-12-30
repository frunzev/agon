#![cfg(test)]
#[path = "../account_properties/mod.rs"]
mod account_properties;
#[path = "../additions_format.rs"]
mod additions_format;
#[path = "../audit/mod.rs"]
mod audit;
#[path = "../business_rules/mod.rs"]
mod business_rules;
#[path = "../../features/change_role/tests/mod.rs"]
mod change_role;
#[path = "../../features/connect_devices/tests/mod.rs"]
mod connect_devices;
#[path = "../core_rules_properties/mod.rs"]
mod core_rules_properties;
#[path = "../device/mod.rs"]
mod device;
#[path = "../device_kind_format.rs"]
mod device_kind_format;
#[path = "../../features/keep_backup/tests/mod.rs"]
mod keep_backup;
#[path = "../link/mod.rs"]
mod link;
#[path = "../../features/pair_device/tests/mod.rs"]
mod pair_device;
#[path = "../../features/revoke_device/tests/mod.rs"]
mod revoke_device;
#[path = "../schedule_scope_task_properties/mod.rs"]
mod schedule_scope_task_properties;
#[path = "../security/mod.rs"]
mod security;
#[path = "../server/mod.rs"]
mod server;
#[path = "../server_group_format.rs"]
mod server_group_format;
#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;
#[path = "../wire_format.rs"]
mod wire_format;
