#![cfg(test)]

mod agent_choice_tests;
mod agent_question_properties;
mod approval_decisions;
mod approval_tests;
mod attached_file_properties;
mod audit_tests;
mod authentication_tests;
mod backup_request_properties;
mod branching_fixtures;
mod branching_run_tests;
mod catalog_change_tests;
mod catalog_tests;
mod claim_example_tests;
mod claim_fixtures;
mod claim_tests;
mod client_change_properties;
mod command_line_tests;
mod deletion_cascade_tests;
mod deletion_fixtures;
mod deletion_tests;
mod device_kind_tests;
mod device_role_change_properties;
mod device_role_fixtures;
mod device_tests;
mod event_tests;
mod failure_report_tests;
mod fan_out_tests;
mod fixtures;
mod follow_up_fixtures;
mod follow_up_tests;
mod forgotten_work_tests;
mod fuzz_tests;
mod hosting_tests;
mod job_mark_deletion_tests;
mod job_schedule_change_properties;
mod library_edit_tests;
mod library_fixtures;
mod listing_tests;
mod local_folder_tests;
mod lost_step_properties;
mod machine_outage_properties;
mod machine_registration_properties;
mod manual_clock;
mod operations;
mod ordered_claims;
mod pairing_cancel_tests;
mod pairing_exchange_example_tests;
mod pairing_exchange_tests;
mod pairing_fixtures;
mod pairing_tests;
mod parallel_runtime;
mod parallel_unfinished_work_tests;
mod peer_link_tests;
mod persistence_tests;
mod person_step_tests;
mod place_claim_tests;
mod protected_files_tests;
mod replay_tests;
mod replica_copy_tests;
mod replica_tests;
mod requeue_example_tests;
mod requeue_fixtures;
mod requeue_tests;
mod requirement_review_tests;
mod review_loop_workflow;
mod rule_edit_tests;
mod run_fixtures;
mod run_property_tests;
mod run_requests;
mod run_status_summary;
mod run_tests;
mod run_token_properties;
mod runless_approval_tests;
mod runner_death_tests;
mod saved_state;
mod scheduler_failure_properties;
mod scheduler_tests;
mod server_group_fixtures;
mod server_group_tests;
mod setup_code_tests;
mod signature_check_fixtures;
mod signed_run_attempts;
mod signing_request_properties;
mod skill_edit_tests;
mod skill_improvement_fixtures;
mod skill_improvement_tests;
mod started_pairing;
mod step_claim_tests;
mod takeover_tests;
mod test_client;
mod unknown_item_tests;
mod unsaved_requeue_properties;
mod unverifiable_signature_tests;
mod workflow_fixtures;
mod workflow_message_choice_properties;
mod workflow_snapshot_tests;
mod workflow_tests;
mod workspace_approval_tests;
mod workspace_deletion_tests;
mod workspace_task_tests;
mod writer_schedule_tests;
mod writer_simulation;

#[path = "../../../orchestration-core/tests/repository_and_run_properties/address_strategies.rs"]
mod address_strategies;
#[path = "../approval_and_retry_properties/mod.rs"]
mod approval_and_retry_properties;
#[path = "../backup_route_properties/mod.rs"]
mod backup_route_properties;
#[path = "../chat_follow_up_properties/mod.rs"]
mod chat_follow_up_properties;
#[path = "../dangling_record_properties/mod.rs"]
mod dangling_record_properties;
#[path = "../finished_run_properties/mod.rs"]
mod finished_run_properties;
#[path = "../live_run_event_table_properties/mod.rs"]
mod live_run_event_table_properties;
#[path = "../request_refusal_properties/mod.rs"]
mod request_refusal_properties;
#[path = "../rule_title_properties/mod.rs"]
mod rule_title_properties;
#[path = "../run_recovery_properties/mod.rs"]
mod run_recovery_properties;
#[path = "../runner_audit_properties/mod.rs"]
mod runner_audit_properties;
#[path = "../runner_slot_properties/mod.rs"]
mod runner_slot_properties;
#[path = "../server_group_refusal_properties/mod.rs"]
mod server_group_refusal_properties;
#[path = "../single_active_run_properties/mod.rs"]
mod single_active_run_properties;
#[path = "../stored_address_properties/mod.rs"]
mod stored_address_properties;
#[path = "../workflow_signing_gap_properties/mod.rs"]
mod workflow_signing_gap_properties;
