#![cfg(test)]
#[allow(dead_code)]
#[path = "shared_support/mod.rs"]
mod support;

mod audit_reader_properties;
mod audit_tests;
mod authentication_tests;
mod command_line_tests;
mod counted_request_properties;
mod earlier_data_properties;
mod earlier_name_properties;
mod early_refusal_properties;
mod event_tests;
mod failure_report_tests;
mod fuzz_tests;
mod half_closed_caller_properties;
mod hosting_tests;
mod lost_answer_properties;
mod operations;
mod persistence_tests;
mod replay_tests;
mod request_receiver_properties;
mod request_refusal_properties;
mod saved_workspace_format_properties;
mod scheduler_failure_properties;
mod slow_caller_properties;
mod stored_address_properties;
mod stream_caller;
mod unsaved_requeue_properties;
mod unsigned_body_properties;
mod writer_schedule_tests;
mod writer_simulation;
