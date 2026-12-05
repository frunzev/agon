mod agent_credential_properties;
mod agent_login_tests;
mod agent_place_properties;
mod agent_place_tests;
mod app_server_view_properties;
mod approval_flow_tests;
mod approval_setting_command_tests;
mod branching_flow_tests;
mod catalog_change_flow_tests;
mod catalog_command_tests;
mod checked_link_properties;
mod chosen_folder_command_tests;
mod chosen_folder_properties;
mod command_parsing_properties;
mod content_sealing_properties;
mod credential_passing_properties;
mod cross_network_join_tests;
mod deletion_command_tests;
mod device_record_properties;
mod draft_answer_default_properties;
mod draft_completeness_properties;
mod drafting_prompt_examples;
mod drafting_prompt_properties;
mod encrypted_store_properties;
mod end_to_end_tests;
mod fake_engine_tests;
mod file_reader_properties;
mod file_source_order_properties;
mod follow_up_flow_tests;
mod forget_device_tests;
mod host_detection_properties;
mod hosted_server_late_request_tests;
mod hosted_server_stopping_tests;
mod hosting_tests;
mod identity_file_properties;
mod identity_forgetting_properties;
mod image_check_properties;
mod item_answer_properties;
mod item_draft_check_properties;
mod item_draft_command_tests;
mod item_draft_place_tests;
mod kept_step_id_properties;
mod leftover_flow_tests;
mod library_draft_check_properties;
mod library_edit_flow_tests;
mod live_link_tests;
mod local_folder_command_tests;
mod local_folder_creation_tests;
mod local_folder_flow_tests;
mod local_folder_git_tests;
mod local_network_join_tests;
mod login_token_properties;
mod own_copy_file_tests;
mod pairing_ending_tests;
mod pairing_flow_tests;
mod pairing_relay_tests;
mod passed_environment_properties;
mod peer_link_hosting_tests;
mod peer_link_runner_tests;
mod peer_secret_properties;
mod pending_join_properties;
mod preferred_runner_file_tests;
mod project_draft_check_properties;
mod protected_files_command_tests;
mod reader_access_properties;
mod real_draft_answer_tests;
mod rendezvous_record_properties;
mod repository_file_tests;
mod route_path_properties;
mod runner_bridge_tests;
mod runner_control_tests;
mod runner_group_refresh_tests;
mod runner_runtime_tests;
mod screen_view_tests;
mod sealed_content_flow_tests;
mod server_address_properties;
mod server_backup_stop_tests;
mod server_backup_tests;
mod server_group_check_properties;
mod server_order_properties;
mod server_retry_tests;
mod skill_improvement_flow_tests;
mod skill_sealing_properties;
mod skill_workflow_cleanup_tests;
mod support;
mod transient_retry_tests;
mod view_properties;
mod workflow_agent_task_tests;
mod workflow_draft_check_properties;
mod workflow_draft_layout_tests;
mod workflow_draft_naming_tests;
mod workflow_draft_tests;
mod workflow_resave_flow_tests;
mod workflow_resealing_properties;
mod workspace_membership_tests;

#[path = "../account_command_properties/mod.rs"]
mod account_command_properties;
#[path = "../../../orchestration-core/tests/repository_and_run_properties/address_strategies.rs"]
mod address_strategies;
#[path = "../agent_login_properties/mod.rs"]
mod agent_login_properties;
#[path = "../approval_and_forget_properties/mod.rs"]
mod approval_and_forget_properties;
#[path = "../command_handler_properties/mod.rs"]
mod command_handler_properties;
#[path = "../device_file_properties/mod.rs"]
mod device_file_properties;
#[path = "../draft_layout_properties/mod.rs"]
mod draft_layout_properties;
#[path = "../drafted_item_check_properties/mod.rs"]
mod drafted_item_check_properties;
#[path = "../error_kind_properties/mod.rs"]
mod error_kind_properties;
#[path = "../folder_sync_properties/mod.rs"]
mod folder_sync_properties;
#[path = "../hosting_problem_kind_properties/mod.rs"]
mod hosting_problem_kind_properties;
#[path = "../hosting_properties/mod.rs"]
mod hosting_properties;
#[path = "../identity_store_properties/mod.rs"]
mod identity_store_properties;
#[path = "../item_drafting_properties/mod.rs"]
mod item_drafting_properties;
#[path = "../library_and_project_command_properties/mod.rs"]
mod library_and_project_command_properties;
#[path = "../local_join_attempt_properties/mod.rs"]
mod local_join_attempt_properties;
#[path = "../local_network_properties/mod.rs"]
mod local_network_properties;
#[path = "../local_search_limit_properties/mod.rs"]
mod local_search_limit_properties;
#[path = "../login_secret_and_status_properties/mod.rs"]
mod login_secret_and_status_properties;
#[path = "../node_access_properties/mod.rs"]
mod node_access_properties;
#[path = "../node_leftover_properties/mod.rs"]
mod node_leftover_properties;
#[path = "../node_runtime_properties/mod.rs"]
mod node_runtime_properties;
#[path = "../pairing_withdraw_properties/mod.rs"]
mod pairing_withdraw_properties;
#[path = "../rendezvous_pairing_properties/mod.rs"]
mod rendezvous_pairing_properties;
#[path = "../reply_and_host_properties/mod.rs"]
mod reply_and_host_properties;
#[path = "../restart_reachability_properties/mod.rs"]
mod restart_reachability_properties;
#[path = "../revocation_and_repository_properties/mod.rs"]
mod revocation_and_repository_properties;
#[path = "../rule_title_properties/mod.rs"]
mod rule_title_properties;
#[path = "../../../orchestration-server/tests/rule_title_properties/rule_title_strategies.rs"]
mod rule_title_strategies;
#[path = "../run_stop_properties/mod.rs"]
mod run_stop_properties;
#[path = "../runner_bridge_properties/mod.rs"]
mod runner_bridge_properties;
#[path = "../runner_host_properties/mod.rs"]
mod runner_host_properties;
#[path = "../runner_launch_properties/mod.rs"]
mod runner_launch_properties;
#[path = "../sealing_properties/mod.rs"]
mod sealing_properties;
#[path = "../server_hosting_backup_properties/mod.rs"]
mod server_hosting_backup_properties;
#[path = "../skill_and_signing_properties/mod.rs"]
mod skill_and_signing_properties;
#[path = "../work_command_properties/mod.rs"]
mod work_command_properties;
#[path = "../workflow_signing_gap_properties/mod.rs"]
mod workflow_signing_gap_properties;
