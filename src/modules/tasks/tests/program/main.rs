#![cfg(test)]
#[path = "../../features/answer_question/tests/mod.rs"]
mod answer_question;
#[path = "../approval_action_format.rs"]
mod approval_action_format;
#[path = "../../features/approve_request/tests/mod.rs"]
mod approve_request;
#[path = "../branching_format.rs"]
mod branching_format;
#[path = "../business_rules/mod.rs"]
mod business_rules;
#[path = "../../features/confirm_work/tests/mod.rs"]
mod confirm_work;
#[path = "../core_rules_properties/mod.rs"]
mod core_rules_properties;
#[path = "../device/mod.rs"]
mod device;
#[path = "../mirrored_rule_table_properties/mod.rs"]
mod mirrored_rule_table_properties;
#[path = "../../features/repeat_as_job/tests/mod.rs"]
mod repeat_as_job;
#[path = "../repository_and_run_properties/mod.rs"]
mod repository_and_run_properties;
#[path = "../run_engine_fix_properties/mod.rs"]
mod run_engine_fix_properties;
#[path = "../../features/run_task/tests/mod.rs"]
mod run_task;
#[path = "../schedule_description_table_properties/mod.rs"]
mod schedule_description_table_properties;
#[path = "../schedule_model_table_properties/mod.rs"]
mod schedule_model_table_properties;
#[path = "../schedule_scope_run_table_properties/mod.rs"]
mod schedule_scope_run_table_properties;
#[path = "../schedule_scope_task_properties/mod.rs"]
mod schedule_scope_task_properties;
#[path = "../security/mod.rs"]
mod security;
#[path = "../server/mod.rs"]
mod server;
#[path = "../../features/start_task/tests/mod.rs"]
mod start_task;
#[allow(dead_code)]
#[path = "../support/mod.rs"]
mod support;
#[path = "../task_summary_table_properties/mod.rs"]
mod task_summary_table_properties;
#[path = "../../features/use_terminal/tests/mod.rs"]
mod use_terminal;
