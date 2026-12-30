#[path = "../../../../start/device/tests/support/address_strategies.rs"]
pub mod address_strategies;
#[path = "../../../../start/device/tests/support/announcement_watching.rs"]
pub mod announcement_watching;
#[path = "../../../../start/device/tests/support/answer_changing_server.rs"]
pub mod answer_changing_server;
#[path = "../../../../start/device/tests/support/bare_node.rs"]
pub mod bare_node;
#[path = "../../../../start/device/tests/support/build_box.rs"]
pub mod build_box;
#[path = "../../../../start/device/tests/support/case_folders.rs"]
pub mod case_folders;
#[path = "../../../../start/device/tests/support/changing_group.rs"]
pub mod changing_group;
#[path = "../../../../start/device/tests/support/client_pairing.rs"]
pub mod client_pairing;
#[path = "../../../../start/device/tests/support/code_join_retries.rs"]
pub mod code_join_retries;
#[path = "../../../../start/device/tests/support/command_builders.rs"]
pub mod command_builders;
#[path = "../../../../start/device/tests/support/command_strategies.rs"]
pub mod command_strategies;
#[path = "../../../../start/device/tests/support/entity_strategies.rs"]
pub mod entity_strategies;
#[path = "../../../../start/device/tests/support/error_description.rs"]
pub mod error_description;
#[path = "../../../../start/device/tests/support/fake_agent_process.rs"]
pub mod fake_agent_process;
#[path = "../../../../start/device/tests/support/fake_engine.rs"]
pub mod fake_engine;
#[path = "../../../../start/device/tests/support/file_reader_samples.rs"]
pub mod file_reader_samples;
#[path = "../../../../start/device/tests/support/folder_contents.rs"]
pub mod folder_contents;
#[path = "../../../../start/device/tests/support/free_port.rs"]
pub mod free_port;
#[path = "../../../../start/device/tests/support/git_origin.rs"]
pub mod git_origin;
#[path = "../../../../start/device/tests/support/granted_devices.rs"]
pub mod granted_devices;
#[path = "../../../../start/device/tests/support/group_strategies.rs"]
pub mod group_strategies;
#[path = "../../../../start/device/tests/support/hardware_node.rs"]
pub mod hardware_node;
#[path = "../../../../start/device/tests/support/host_process.rs"]
pub mod host_process;
#[path = "../../../../start/device/tests/support/hosting_steps.rs"]
pub mod hosting_steps;
#[path = "../../../../start/device/tests/support/join_finishing.rs"]
pub mod join_finishing;
#[path = "../../../../start/device/tests/support/json_text.rs"]
pub mod json_text;
#[path = "../../../../start/device/tests/support/kept_credential.rs"]
pub mod kept_credential;
#[path = "../../../../start/device/tests/support/kept_keys.rs"]
pub mod kept_keys;
#[path = "../../../../start/device/tests/support/link_points.rs"]
pub mod link_points;
#[path = "../../../../start/device/tests/support/live_link_exchange.rs"]
pub mod live_link_exchange;
#[path = "../../../../start/device/tests/support/local_app_server.rs"]
pub mod local_app_server;
#[path = "../../../../start/device/tests/support/login_runner.rs"]
pub mod login_runner;
#[path = "../../../../start/device/tests/support/node_process.rs"]
pub mod node_process;
#[path = "../../../../start/device/tests/support/own_runners.rs"]
pub mod own_runners;
#[path = "../../../../start/device/tests/support/paired_backups.rs"]
pub mod paired_backups;
#[path = "../../../../start/device/tests/support/pairing_code_samples.rs"]
pub mod pairing_code_samples;
#[path = "../../../../start/device/tests/support/pairing_steps.rs"]
pub mod pairing_steps;
#[path = "../../../../start/device/tests/support/peer_samples.rs"]
pub mod peer_samples;
#[path = "../../../../start/device/tests/support/plain_names.rs"]
pub mod plain_names;
#[path = "../../../../start/device/tests/support/property_failure.rs"]
pub mod property_failure;
#[path = "../../../../start/device/tests/support/relay_server.rs"]
pub mod relay_server;
#[path = "../../../../start/device/tests/support/reply_success.rs"]
pub mod reply_success;
#[path = "../../../../start/device/tests/support/response_rewriting.rs"]
pub mod response_rewriting;
#[path = "../../../../start/device/tests/support/runner_access.rs"]
pub mod runner_access;
#[path = "../../../../start/device/tests/support/runtime_commands.rs"]
pub mod runtime_commands;
#[path = "../../../../start/device/tests/support/runtime_configuration.rs"]
pub mod runtime_configuration;
#[path = "../../../../start/device/tests/support/runtime_replies.rs"]
pub mod runtime_replies;
#[path = "../../../../start/device/tests/support/saved_peer_secret.rs"]
pub mod saved_peer_secret;
#[path = "../../../../start/device/tests/support/sealed_store_checks.rs"]
pub mod sealed_store_checks;
#[path = "../../../../start/device/tests/support/server_access.rs"]
pub mod server_access;
#[path = "../../../../start/device/tests/support/server_backups.rs"]
pub mod server_backups;
#[path = "../../../../start/device/tests/support/server_opening.rs"]
pub mod server_opening;
#[path = "../../../../start/device/tests/support/service_browser.rs"]
pub mod service_browser;
#[path = "../../../../start/device/tests/support/shown_approvals.rs"]
pub mod shown_approvals;
#[path = "../../../../start/device/tests/support/shown_workflows.rs"]
pub mod shown_workflows;
#[path = "../../../../start/device/tests/support/signed_groups.rs"]
pub mod signed_groups;
#[path = "../../../../start/device/tests/support/tampering_server.rs"]
pub mod tampering_server;
#[path = "../../../../start/device/tests/support/task_runs.rs"]
pub mod task_runs;
#[path = "../../../../start/device/tests/support/temporary_identity_store.rs"]
pub mod temporary_identity_store;
#[path = "../../../../start/device/tests/support/test_device.rs"]
pub mod test_device;
#[cfg(unix)]
#[path = "../../../../start/device/tests/support/test_rerun.rs"]
pub mod test_rerun;
#[path = "../../../../start/device/tests/support/test_server.rs"]
pub mod test_server;
#[path = "../../../../start/device/tests/support/thread_serving.rs"]
pub mod thread_serving;
#[path = "../../../../start/device/tests/support/two_nodes.rs"]
pub mod two_nodes;
#[path = "../../../../start/device/tests/support/waiting.rs"]
pub mod waiting;
#[path = "../../../../start/device/tests/support/words_confirmation.rs"]
pub mod words_confirmation;
#[path = "../../../../shared/tests/encryption"]
pub mod encryption {
    pub mod secret_strategies;
    pub mod signer_support;
}
#[path = "../../../../start/device/tests/support/agent_login_properties"]
pub mod agent_login_properties {
    pub mod login_steps;
}
#[path = "../../../../start/device/tests/support/approver_pairing_properties"]
pub mod approver_pairing_properties {
    pub mod approver_desk;
    pub mod at_once;
    pub mod command_device;
    pub mod meddling_server;
}
#[path = "../../../../start/device/tests/support/command_handler_properties"]
pub mod command_handler_properties {
    pub mod command_shapes;
    pub mod handler_desk;
    pub mod shape_checks;
}
#[path = "../../../../start/device/tests/support/core_rules_properties"]
pub mod core_rules_properties {
    pub mod chat_workspace_properties;
}
#[path = "../../../../start/device/tests/support/hosting_properties"]
pub mod hosting_properties {
    pub mod backup_group;
    pub mod hosting_desk;
    pub mod logged_host;
    pub mod process_group;
}
#[path = "../../../../start/device/tests/support/library_and_project_command_properties"]
pub mod library_and_project_command_properties {
    pub mod library_desk;
}
#[path = "../../../../start/device/tests/support/local_network_properties"]
pub mod local_network_properties {
    pub mod link_message_samples;
}
#[path = "../../../../start/device/tests/support/node_access_properties"]
pub mod node_access_properties {
    pub mod access_node;
}
#[path = "../../../../start/device/tests/support/node_leftover_properties"]
pub mod node_leftover_properties {
    pub mod failed_hosting_status;
    pub mod groupless_hosting;
    pub mod hosting_problem_steps;
}
#[path = "../../../../start/device/tests/support/node_runtime_properties"]
pub mod node_runtime_properties {
    pub mod damaged_server_records;
    pub mod fake_runner;
    pub mod forged_workspace;
    pub mod forging_server;
    pub mod listening_peer;
    pub mod peer_publishing;
    pub mod separate_runner;
    pub mod watch_desk;
}
#[path = "../../../../start/device/tests/support/process_survival/mod.rs"]
pub mod process_survival;
#[path = "../../../../start/device/tests/support/reply_and_host_properties"]
pub mod reply_and_host_properties {
    pub mod host_runs;
}
#[path = "../../../../start/device/tests/support/repository_and_run_properties"]
pub mod repository_and_run_properties {
    pub mod address_strategies;
}
pub mod requirements;
#[path = "../../../../start/device/tests/support/revocation_and_repository_properties"]
pub mod revocation_and_repository_properties {
    pub mod refusal_steps;
}
#[path = "../../../../start/device/tests/support/runner_bridge_properties"]
pub mod runner_bridge_properties {
    pub mod damaged_device_records;
}
#[path = "../../../../start/device/tests/support/sealing_properties"]
pub mod sealing_properties {
    pub mod sealing_samples;
    pub mod workflow_signature_properties;
    pub mod workflow_signing_steps;
    pub mod workflow_view_properties;
}
#[path = "../../../../start/device/tests/support/security"]
pub mod security {
    pub mod support;
}
#[path = "../../../../start/device/tests/support/server_hosting_backup_properties"]
pub mod server_hosting_backup_properties {
    pub mod folder_locks;
    pub mod hosted_files;
    pub mod hosting_folder;
    pub mod runtime_steps;
}
#[path = "../../../../start/device/tests/support/server_properties"]
pub mod server_properties {
    pub mod approval_decisions;
    pub mod attached_file_properties;
    pub mod branching_fixtures;
    pub mod claim_fixtures;
    pub mod deletion_fixtures;
    pub mod device_place_fixtures;
    pub mod device_role_fixtures;
    pub mod earlier_name_fixtures;
    pub mod fixtures;
    pub mod follow_up_fixtures;
    pub mod helper_device;
    pub mod library_access_fixtures;
    pub mod library_fixtures;
    pub mod local_folder_tests;
    pub mod lost_step_properties;
    pub mod manual_clock;
    pub mod outsider_access_properties;
    pub mod pairing_fixtures;
    pub mod placed_account;
    pub mod removal_fixtures;
    pub mod requeue_fixtures;
    pub mod run_fixtures;
    pub mod run_requests;
    pub mod saved_state;
    pub mod schedule_samples;
    pub mod server_group_fixtures;
    pub mod signature_check_fixtures;
    pub mod skill_improvement_fixtures;
    pub mod started_pairing;
    pub mod test_client;
    pub mod test_requests;
    pub mod workflow_fixtures;
}
#[path = "../../../../start/device/tests/support/simulated_engine/mod.rs"]
pub mod simulated_engine;
#[path = "../../../../start/device/tests/support/stored_address_properties"]
pub mod stored_address_properties {
    pub mod old_stored_addresses;
}
#[path = "../../../../start/device/tests/support/tampered_answer_properties"]
pub mod tampered_answer_properties {
    pub mod tampered_desk;
}
#[path = "../../../../start/device/tests/support/work_command_properties"]
pub mod work_command_properties {
    pub mod work_desk;
    pub mod workflow_desk;
}
