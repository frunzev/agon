#[path = "../../../../start/device/tests/support/answer_changing_server.rs"]
pub mod answer_changing_server;
#[path = "../../../../start/device/tests/support/bare_node.rs"]
pub mod bare_node;
#[path = "../../../../start/device/tests/support/branch_subjects.rs"]
pub mod branch_subjects;
#[path = "../../../../start/device/tests/support/build_box.rs"]
pub mod build_box;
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
#[path = "../../../../start/device/tests/support/file_reader_samples.rs"]
pub mod file_reader_samples;
#[path = "../../../../start/device/tests/support/folder_checks.rs"]
pub mod folder_checks;
#[path = "../../../../start/device/tests/support/folder_contents.rs"]
pub mod folder_contents;
#[path = "../../../../start/device/tests/support/free_port.rs"]
pub mod free_port;
#[path = "../../../../start/device/tests/support/git_origin.rs"]
pub mod git_origin;
#[path = "../../../../start/device/tests/support/granted_devices.rs"]
pub mod granted_devices;
#[path = "../../../../start/device/tests/support/hardware_node.rs"]
pub mod hardware_node;
#[path = "../../../../start/device/tests/support/host_process.rs"]
pub mod host_process;
#[path = "../../../../start/device/tests/support/hosted_runner.rs"]
pub mod hosted_runner;
#[path = "../../../../start/device/tests/support/hosting_steps.rs"]
pub mod hosting_steps;
#[path = "../../../../start/device/tests/support/join_finishing.rs"]
pub mod join_finishing;
#[path = "../../../../start/device/tests/support/json_text.rs"]
pub mod json_text;
#[path = "../../../../start/device/tests/support/kept_keys.rs"]
pub mod kept_keys;
#[path = "../../../../start/device/tests/support/link_attempt.rs"]
pub mod link_attempt;
#[path = "../../../../start/device/tests/support/link_points.rs"]
pub mod link_points;
#[path = "../../../../start/device/tests/support/live_link_exchange.rs"]
pub mod live_link_exchange;
#[path = "../../../../start/device/tests/support/local_app_server.rs"]
pub mod local_app_server;
#[path = "../../../../start/device/tests/support/node_error_strategies.rs"]
pub mod node_error_strategies;
#[path = "../../../../start/device/tests/support/node_process.rs"]
pub mod node_process;
#[path = "../../../../start/device/tests/support/own_runners.rs"]
pub mod own_runners;
#[path = "../../../../start/device/tests/support/paired_nodes.rs"]
pub mod paired_nodes;
#[path = "../../../../start/device/tests/support/pairing_steps.rs"]
pub mod pairing_steps;
#[path = "../../../../start/device/tests/support/prepared_workspace_checks.rs"]
pub mod prepared_workspace_checks;
#[path = "../../../../start/device/tests/support/property_failure.rs"]
pub mod property_failure;
#[path = "../../../../start/device/tests/support/reply_success.rs"]
pub mod reply_success;
#[path = "../../../../start/device/tests/support/response_rewriting.rs"]
pub mod response_rewriting;
#[path = "../../../../start/device/tests/support/run_chat_texts.rs"]
pub mod run_chat_texts;
#[path = "../../../../start/device/tests/support/runner_access.rs"]
pub mod runner_access;
#[path = "../../../../start/device/tests/support/runner_address.rs"]
pub mod runner_address;
#[path = "../../../../start/device/tests/support/runtime_commands.rs"]
pub mod runtime_commands;
#[path = "../../../../start/device/tests/support/runtime_configuration.rs"]
pub mod runtime_configuration;
#[path = "../../../../start/device/tests/support/runtime_replies.rs"]
pub mod runtime_replies;
#[path = "../../../../start/device/tests/support/saved_peer_secret.rs"]
pub mod saved_peer_secret;
#[path = "../../../../start/device/tests/support/server_access.rs"]
pub mod server_access;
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
#[path = "../../../../start/device/tests/support/workflow_step_builder.rs"]
pub mod workflow_step_builder;
#[path = "../../../../shared/tests/encryption"]
pub mod encryption {
    pub mod secret_strategies;
    pub mod signer_support;
}
#[path = "../../../../shared/tests/scope"]
pub mod scope {
    pub mod scope_strategies;
}
#[path = "../../../../start/device/tests/support/agent_reading/mod.rs"]
pub mod agent_reading;
#[path = "../../../../start/device/tests/support/agent_streams"]
pub mod agent_streams {
    pub mod gemini_lines;
    pub mod stream_support;
}
#[path = "../../../../start/device/tests/support/approval_and_forget_properties"]
pub mod approval_and_forget_properties {
    pub mod unreadable_approval_desk;
}
#[path = "../../../../start/device/tests/support/approver_pairing_properties"]
pub mod approver_pairing_properties {
    pub mod command_device;
}
#[path = "../../../../start/device/tests/support/business_rules"]
pub mod business_rules {
    pub mod branching_strategies;
    pub mod entity_strategies;
    pub mod routing_fixtures;
    pub mod run_fixtures;
    pub mod workflow_strategies;
}
#[path = "../../../../start/device/tests/support/claude_lines/mod.rs"]
pub mod claude_lines;
#[path = "../../../../start/device/tests/support/command_handler_properties"]
pub mod command_handler_properties {
    pub mod command_shapes;
    pub mod handler_desk;
    pub mod name_checks;
    pub mod shape_checks;
}
#[path = "../../../../start/device/tests/support/core_rules_properties"]
pub mod core_rules_properties {
    pub mod agent_choice_strategies;
}
#[path = "../../../../start/device/tests/support/forged_records/mod.rs"]
pub mod forged_records;
#[path = "../../../../start/device/tests/support/git_branch_check/mod.rs"]
pub mod git_branch_check;
#[path = "../../../../start/device/tests/support/git_support/mod.rs"]
pub mod git_support;
#[path = "../../../../start/device/tests/support/hub_files_and_terminal_properties"]
pub mod hub_files_and_terminal_properties {
    pub mod held_folders;
    pub mod linked_task_folder;
}
#[path = "../../../../start/device/tests/support/json_texts/mod.rs"]
pub mod json_texts;
#[path = "../../../../start/device/tests/support/local_network_properties"]
pub mod local_network_properties {
    pub mod link_message_samples;
}
#[path = "../../../../start/device/tests/support/node_leftover_properties"]
pub mod node_leftover_properties {
    pub mod failed_hosting_status;
    pub mod hosting_problem_steps;
}
#[path = "../../../../start/device/tests/support/node_runtime_properties"]
pub mod node_runtime_properties {
    pub mod damaged_server_records;
    pub mod fake_runner;
    pub mod listening_peer;
    pub mod peer_publishing;
    pub mod separate_runner;
    pub mod watch_desk;
}
#[path = "../../../../start/device/tests/support/parallel_creation/mod.rs"]
pub mod parallel_creation;
#[path = "../../../../start/device/tests/support/planted_programs/mod.rs"]
pub mod planted_programs;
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
pub mod requirements;
#[path = "../../../../start/device/tests/support/restricted_rerun/mod.rs"]
pub mod restricted_rerun;
#[path = "../../../../start/device/tests/support/rule_samples"]
pub mod rule_samples {
    pub mod all_weekdays;
}
pub mod runner;
#[path = "../../../../start/device/tests/support/runner_bridge_properties"]
pub mod runner_bridge_properties {
    pub mod damaged_device_records;
    pub mod file_host_fixture;
    pub mod file_host_steps;
    pub mod runner_settings_samples;
    #[cfg(unix)]
    pub mod shell_desk;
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
#[path = "../../../../start/device/tests/support/sealing_properties"]
pub mod sealing_properties {
    pub mod sealing_samples;
}
#[path = "../../../../start/device/tests/support/security"]
pub mod security {
    pub mod support;
}
#[path = "../../../../start/device/tests/support/server_hosting_backup_properties"]
pub mod server_hosting_backup_properties {
    pub mod runtime_steps;
}
pub mod server_properties;
#[path = "../../../../start/device/tests/support/simulated_engine/mod.rs"]
pub mod simulated_engine;
#[path = "../../../../start/device/tests/support/skill_and_signing_properties"]
pub mod skill_and_signing_properties {
    pub mod unreadable_skill_desk;
}
#[path = "../../../../start/device/tests/support/stream_and_clone_properties"]
pub mod stream_and_clone_properties {
    pub mod local_address;
}
#[path = "../../../../start/device/tests/support/tampered_answer_properties"]
pub mod tampered_answer_properties {
    pub mod tampered_desk;
}
#[path = "../../../../start/device/tests/support/text_and_worktree_properties"]
pub mod text_and_worktree_properties {
    pub mod locked_folder;
    pub mod tool_events;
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
