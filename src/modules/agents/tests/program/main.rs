#![cfg(test)]
#[path = "../business_rules/mod.rs"]
mod business_rules;
#[path = "../../features/choose_agent/tests/mod.rs"]
mod choose_agent;
#[path = "../../features/connect_agent/tests/mod.rs"]
mod connect_agent;
#[path = "../core_rules_properties/mod.rs"]
mod core_rules_properties;
#[path = "../device/mod.rs"]
mod device;
#[path = "../../features/edit_rules/tests/mod.rs"]
mod edit_rules;
#[path = "../../features/edit_skills/tests/mod.rs"]
mod edit_skills;
#[path = "../rule_samples/mod.rs"]
mod rule_samples;
#[path = "../rule_title_white_space_properties/mod.rs"]
mod rule_title_white_space_properties;
#[path = "../../features/run_agent/tests/mod.rs"]
mod run_agent;
#[path = "../schedule_scope_task_properties/mod.rs"]
mod schedule_scope_task_properties;
#[path = "../server/mod.rs"]
mod server;
#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;
#[path = "../../features/talk_with_agon/tests/mod.rs"]
mod talk_with_agon;
#[path = "../validation_fix_properties/mod.rs"]
mod validation_fix_properties;
