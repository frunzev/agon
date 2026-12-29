#![cfg(test)]

mod agent_choice_tests;
mod agent_question_properties;
mod approval_decisions;
mod approval_tests;
mod attached_file_properties;
mod audit_reader_properties;
mod audit_tests;
mod authentication_tests;
mod backup_keeper_access_properties;
mod backup_request_properties;
mod branching_fixtures;
mod branching_run_tests;
mod catalog_change_tests;
mod catalog_tests;
mod chat_access_fixtures;
mod chat_access_properties;
mod claim_example_tests;
mod claim_fixtures;
mod claim_tests;
mod client_change_properties;
mod command_line_tests;
mod counted_request_properties;
mod deletion_cascade_tests;
mod deletion_fixtures;
mod deletion_tests;
mod device_kind_tests;
mod device_place_fixtures;
mod device_role_change_properties;
mod device_role_fixtures;
mod device_tests;
mod earlier_data_properties;
mod earlier_device_properties;
mod early_refusal_properties;
mod empty_workspace_properties;
mod event_tests;
mod failure_report_tests;
mod fan_out_tests;
mod fixtures;
mod follow_up_fixtures;
mod follow_up_tests;
mod foreign_address_properties;
mod forgotten_work_tests;
mod fuzz_tests;
mod grant_samples;
mod granted_device_properties;
mod guest_device_change_properties;
mod half_closed_caller_properties;
mod helper_device;
mod hosting_tests;
mod job_mark_deletion_tests;
mod job_schedule_change_properties;
mod kept_server_place_properties;
mod known_caller_properties;
mod last_client_properties;
mod last_seen_properties;
mod late_message_properties;
mod left_workspace_properties;
mod library_access_fixtures;
mod library_attempts;
mod library_edit_tests;
mod library_fixtures;
mod listing_tests;
mod local_folder_tests;
mod lost_answer_properties;
mod lost_step_properties;
mod machine_outage_properties;
mod machine_registration_properties;
mod made_up_step_properties;
mod manual_clock;
mod operations;
mod ordered_claims;
mod outsider_access_properties;
mod outsider_approval_properties;
mod outsider_change_properties;
mod outsider_creation_properties;
mod outsider_library_properties;
mod pairing_cancel_tests;
mod pairing_exchange_example_tests;
mod pairing_exchange_tests;
mod pairing_fixtures;
mod pairing_limit_properties;
mod pairing_tests;
mod parallel_runtime;
mod parallel_unfinished_work_tests;
mod peer_link_tests;
mod persistence_tests;
mod person_step_tests;
mod place_claim_tests;
mod placed_account;
mod placeless_item_properties;
mod project_change_properties;
mod protected_files_tests;
mod published_address_properties;
mod removal_fixtures;
mod removed_keeper_properties;
mod repeated_batch_properties;
mod replay_tests;
mod replica_copy_tests;
mod replica_tests;
mod request_body_properties;
mod request_receiver_properties;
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
mod saved_copy_age_properties;
mod saved_state;
mod scheduler_failure_properties;
mod scheduler_tests;
mod server_group_fixtures;
mod server_group_tests;
mod setup_code_tests;
mod shared_skill_properties;
mod shown_runner_properties;
mod signature_check_fixtures;
mod signed_run_attempts;
mod signed_workspace_key_properties;
mod signing_request_properties;
mod skill_edit_tests;
mod skill_improvement_fixtures;
mod skill_improvement_tests;
mod slow_caller_properties;
#[cfg(unix)]
mod slow_file_properties;
mod started_pairing;
mod step_change_text_properties;
mod step_claim_tests;
mod stopped_agent_properties;
mod stored_file_properties;
mod stranded_step_properties;
mod stream_caller;
mod subscription_claim_properties;
mod taken_link_key_properties;
mod takeover_requeue_properties;
mod takeover_tests;
mod test_client;
mod test_requests;
mod trusted_copy_properties;
mod unknown_item_tests;
mod unsaved_requeue_properties;
mod unsigned_body_properties;
mod unverifiable_signature_tests;
mod upload_body;
mod upload_steps;
mod used_workflow_deletion_properties;
mod waiting_copy_properties;
mod waiting_request_properties;
mod workflow_fixtures;
mod workflow_message_choice_properties;
mod workflow_snapshot_tests;
mod workflow_tests;
mod working_runner_properties;
mod workspace_approval_tests;
mod workspace_deletion_tests;
mod workspace_name_properties;
mod workspace_reach_properties;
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
