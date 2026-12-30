#[path = "../../../../start/device/tests/support/bare_node.rs"]
pub mod bare_node;
#[path = "../../../../start/device/tests/support/branch_listing.rs"]
pub mod branch_listing;
#[path = "../../../../start/device/tests/support/branch_subjects.rs"]
pub mod branch_subjects;
#[path = "../../../../start/device/tests/support/build_box.rs"]
pub mod build_box;
#[path = "../../../../start/device/tests/support/changing_group.rs"]
pub mod changing_group;
#[path = "../../../../start/device/tests/support/client_pairing.rs"]
pub mod client_pairing;
#[path = "../../../../start/device/tests/support/command_builders.rs"]
pub mod command_builders;
#[path = "../../../../start/device/tests/support/committed_files.rs"]
pub mod committed_files;
#[path = "../../../../start/device/tests/support/entity_strategies.rs"]
pub mod entity_strategies;
#[path = "../../../../start/device/tests/support/error_description.rs"]
pub mod error_description;
#[path = "../../../../start/device/tests/support/fake_agent_process.rs"]
pub mod fake_agent_process;
#[path = "../../../../start/device/tests/support/file_reader_samples.rs"]
pub mod file_reader_samples;
#[path = "../../../../start/device/tests/support/folder_checks.rs"]
pub mod folder_checks;
#[path = "../../../../start/device/tests/support/folder_contents.rs"]
pub mod folder_contents;
#[path = "../../../../start/device/tests/support/folder_laptop.rs"]
pub mod folder_laptop;
#[path = "../../../../start/device/tests/support/free_port.rs"]
pub mod free_port;
#[path = "../../../../start/device/tests/support/git_folders.rs"]
pub mod git_folders;
#[path = "../../../../start/device/tests/support/git_origin.rs"]
pub mod git_origin;
#[path = "../../../../start/device/tests/support/hidden_names.rs"]
pub mod hidden_names;
#[path = "../../../../start/device/tests/support/host_process.rs"]
pub mod host_process;
#[path = "../../../../start/device/tests/support/hosting_steps.rs"]
pub mod hosting_steps;
#[path = "../../../../start/device/tests/support/join_finishing.rs"]
pub mod join_finishing;
#[path = "../../../../start/device/tests/support/json_text.rs"]
pub mod json_text;
#[path = "../../../../start/device/tests/support/kept_keys.rs"]
pub mod kept_keys;
#[path = "../../../../start/device/tests/support/link_points.rs"]
pub mod link_points;
#[path = "../../../../start/device/tests/support/listed_workspace.rs"]
pub mod listed_workspace;
#[path = "../../../../start/device/tests/support/live_link_exchange.rs"]
pub mod live_link_exchange;
#[path = "../../../../start/device/tests/support/local_app_server.rs"]
pub mod local_app_server;
#[path = "../../../../start/device/tests/support/node_process.rs"]
pub mod node_process;
#[path = "../../../../start/device/tests/support/own_runners.rs"]
pub mod own_runners;
#[path = "../../../../start/device/tests/support/pairing_steps.rs"]
pub mod pairing_steps;
#[path = "../../../../start/device/tests/support/plain_names.rs"]
pub mod plain_names;
#[path = "../../../../start/device/tests/support/prepared_workspace_checks.rs"]
pub mod prepared_workspace_checks;
#[path = "../../../../start/device/tests/support/property_failure.rs"]
pub mod property_failure;
#[path = "../../../../start/device/tests/support/reply_success.rs"]
pub mod reply_success;
#[path = "../../../../start/device/tests/support/response_rewriting.rs"]
pub mod response_rewriting;
#[path = "../../../../start/device/tests/support/runner_access.rs"]
pub mod runner_access;
#[path = "../../../../start/device/tests/support/runner_address.rs"]
pub mod runner_address;
#[path = "../../../../start/device/tests/support/runtime_configuration.rs"]
pub mod runtime_configuration;
#[path = "../../../../start/device/tests/support/runtime_replies.rs"]
pub mod runtime_replies;
#[path = "../../../../start/device/tests/support/saved_peer_secret.rs"]
pub mod saved_peer_secret;
#[path = "../../../../start/device/tests/support/server_access.rs"]
pub mod server_access;
#[path = "../../../../start/device/tests/support/server_backups.rs"]
pub mod server_backups;
#[path = "../../../../start/device/tests/support/server_opening.rs"]
pub mod server_opening;
#[path = "../../../../start/device/tests/support/shown_approvals.rs"]
pub mod shown_approvals;
#[path = "../../../../start/device/tests/support/shown_workflows.rs"]
pub mod shown_workflows;
#[path = "../../../../start/device/tests/support/tampering_server.rs"]
pub mod tampering_server;
#[path = "../../../../start/device/tests/support/task_runs.rs"]
pub mod task_runs;
#[path = "../../../../start/device/tests/support/test_device.rs"]
pub mod test_device;
#[path = "../../../../start/device/tests/support/test_server.rs"]
pub mod test_server;
#[path = "../../../../start/device/tests/support/thread_serving.rs"]
pub mod thread_serving;
#[path = "../../../../start/device/tests/support/two_nodes.rs"]
pub mod two_nodes;
#[path = "../../../../start/device/tests/support/two_runners.rs"]
pub mod two_runners;
#[path = "../../../../start/device/tests/support/waiting.rs"]
pub mod waiting;
#[path = "../../../../start/device/tests/support/words_confirmation.rs"]
pub mod words_confirmation;
#[path = "../../../../start/device/tests/support/approver_pairing_properties"]
pub mod approver_pairing_properties {
    pub mod command_device;
}
#[path = "../../../../start/device/tests/support/command_handler_properties"]
pub mod command_handler_properties {
    pub mod command_shapes;
    pub mod handler_desk;
    pub mod shape_checks;
}
#[path = "../../../../start/device/tests/support/core_rules_properties"]
pub mod core_rules_properties {
    pub mod image_headers;
}
#[path = "../../../../start/device/tests/support/forged_records/mod.rs"]
pub mod forged_records;
#[path = "../../../../start/device/tests/support/git_branch_check/mod.rs"]
pub mod git_branch_check;
#[path = "../../../../start/device/tests/support/git_support/mod.rs"]
pub mod git_support;
#[path = "../../../../start/device/tests/support/hosting_properties"]
pub mod hosting_properties {
    pub mod backup_group;
    pub mod hosting_desk;
    pub mod logged_host;
    pub mod process_group;
}
#[path = "../../../../start/device/tests/support/hub_files_and_terminal_properties"]
pub mod hub_files_and_terminal_properties {
    pub mod held_folders;
}
#[path = "../../../../start/device/tests/support/library_and_project_command_properties"]
pub mod library_and_project_command_properties {
    pub mod library_desk;
}
#[path = "../../../../start/device/tests/support/node"]
pub mod node {
    pub mod approval_setting_command_tests;
}
#[path = "../../../../start/device/tests/support/node_runtime_properties"]
pub mod node_runtime_properties {
    pub mod fake_runner;
    pub mod forged_workspace;
    pub mod forging_server;
    pub mod listening_peer;
    pub mod peer_publishing;
    pub mod separate_runner;
    pub mod watch_desk;
}
#[path = "../../../../start/device/tests/support/process_and_cover_properties"]
pub mod process_and_cover_properties {
    pub mod target_folders;
}
#[path = "../../../../start/device/tests/support/process_survival/mod.rs"]
pub mod process_survival;
#[path = "../../../../start/device/tests/support/protection_and_paths_properties"]
pub mod protection_and_paths_properties {
    pub mod hook_running;
    pub mod repository_copies;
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
#[path = "../../../../start/device/tests/support/runner"]
pub mod runner {
    pub mod approval_strategies;
    pub mod assignments;
    pub mod chat_messages;
    pub mod event_queries;
    pub mod executor_support;
    pub mod fake_agent;
    pub mod fake_server;
    pub mod git_support;
    pub mod held_agents;
    pub mod held_files;
    pub mod late_commit_execution_tests;
    pub mod page_desk;
    pub mod person_messages;
    pub mod push_merging_execution_tests;
    pub mod recorded_state;
    pub mod server_refusals;
    pub mod server_rules;
    pub mod shared_tasks;
    pub mod silent_git_server;
    pub mod support;
    pub mod waiting_push_execution_tests;
    pub mod working_steps_tests;
}
#[path = "../../../../start/device/tests/support/runner_bridge_properties"]
pub mod runner_bridge_properties {
    pub mod file_host_fixture;
    pub mod file_host_steps;
}
#[path = "../../../../start/device/tests/support/runner_host_properties"]
pub mod runner_host_properties {
    pub mod claimant_samples;
    pub mod engine_scripts;
}
#[path = "../../../../start/device/tests/support/runner_launch_properties"]
pub mod runner_launch_properties {
    pub mod engine_desk;
    pub mod launch_desk;
}
#[path = "../../../../start/device/tests/support/server_hosting_backup_properties"]
pub mod server_hosting_backup_properties {
    pub mod folder_locks;
    pub mod hosted_files;
}
#[path = "../../../../start/device/tests/support/server_properties"]
pub mod server_properties {
    pub mod approval_tests;
    pub mod catalog_tests;
    pub mod claim_fixtures;
    pub mod deletion_fixtures;
    pub mod device_place_fixtures;
    pub mod fixtures;
    pub mod follow_up_fixtures;
    pub mod helper_device;
    pub mod library_access_fixtures;
    pub mod library_fixtures;
    pub mod manual_clock;
    pub mod outsider_access_properties;
    pub mod pairing_fixtures;
    pub mod run_fixtures;
    pub mod run_requests;
    pub mod saved_state;
    pub mod signature_check_fixtures;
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
#[path = "../../../../start/device/tests/support/stream_and_clone_properties"]
pub mod stream_and_clone_properties {
    pub mod local_address;
}
#[path = "../../../../start/device/tests/support/text_and_worktree_properties"]
pub mod text_and_worktree_properties {
    pub mod locked_folder;
    pub mod worktree_folders;
}
#[path = "../../../../start/device/tests/support/unreadable_file_name_properties"]
pub mod unreadable_file_name_properties {
    pub mod marked_repository;
}
#[path = "../../../../start/device/tests/support/work_command_properties"]
pub mod work_command_properties {
    pub mod work_desk;
}
#[path = "../../../../start/device/tests/support/worktree_support/mod.rs"]
pub mod worktree_support;
