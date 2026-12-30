#![cfg(test)]
#[path = "../../features/add_project/tests/mod.rs"]
mod add_project;
#[path = "../../features/browse_files/tests/mod.rs"]
mod browse_files;
#[path = "../business_rules/mod.rs"]
mod business_rules;
#[path = "../core_rules_properties/mod.rs"]
mod core_rules_properties;
#[path = "../device/mod.rs"]
mod device;
#[path = "../../features/hide_files/tests/mod.rs"]
mod hide_files;
#[path = "../local_address_fix_properties/mod.rs"]
mod local_address_fix_properties;
#[path = "../mirrored_rule_table_properties/mod.rs"]
mod mirrored_rule_table_properties;
#[path = "../protected_pattern_table_properties/mod.rs"]
mod protected_pattern_table_properties;
#[path = "../../features/push_changes/tests/mod.rs"]
mod push_changes;
#[path = "../repository_address_rules_properties/mod.rs"]
mod repository_address_rules_properties;
#[path = "../repository_and_run_properties/mod.rs"]
mod repository_and_run_properties;
#[path = "../../features/review_requirements/tests/mod.rs"]
mod review_requirements;
#[path = "../schedule_scope_run_table_properties/mod.rs"]
mod schedule_scope_run_table_properties;
#[path = "../schedule_scope_task_properties/mod.rs"]
mod schedule_scope_task_properties;
#[path = "../server/mod.rs"]
mod server;
#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;
#[path = "../validation_fix_properties/mod.rs"]
mod validation_fix_properties;
