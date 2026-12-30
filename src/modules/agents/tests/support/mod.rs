#[path = "../../../../start/device/tests/support/agon_desk.rs"]
pub mod agon_desk;
#[path = "../../../../start/device/tests/support/answer_changing_server.rs"]
pub mod answer_changing_server;
#[path = "../../../../start/device/tests/support/bare_node.rs"]
pub mod bare_node;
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
#[path = "../../../../start/device/tests/support/entity_strategies.rs"]
pub mod entity_strategies;
#[path = "../../../../start/device/tests/support/error_description.rs"]
pub mod error_description;
#[path = "../../../../start/device/tests/support/fake_agent_process.rs"]
pub mod fake_agent_process;
#[path = "../../../../start/device/tests/support/fake_engine.rs"]
pub mod fake_engine;
#[path = "../../../../start/device/tests/support/folder_checks.rs"]
pub mod folder_checks;
#[path = "../../../../start/device/tests/support/folder_contents.rs"]
pub mod folder_contents;
#[path = "../../../../start/device/tests/support/free_port.rs"]
pub mod free_port;
#[path = "../../../../start/device/tests/support/git_origin.rs"]
pub mod git_origin;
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
#[path = "../../../../start/device/tests/support/scarce_resource_tests.rs"]
pub mod scarce_resource_tests;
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
#[cfg(unix)]
#[path = "../../../../start/device/tests/support/test_rerun.rs"]
pub mod test_rerun;
#[path = "../../../../start/device/tests/support/test_server.rs"]
pub mod test_server;
#[path = "../../../../start/device/tests/support/thread_serving.rs"]
pub mod thread_serving;
#[path = "../../../../start/device/tests/support/two_nodes.rs"]
pub mod two_nodes;
#[path = "../../../../start/device/tests/support/unsigned_keys.rs"]
pub mod unsigned_keys;
#[path = "../../../../start/device/tests/support/waiting.rs"]
pub mod waiting;
#[path = "../../../../start/device/tests/support/words_confirmation.rs"]
pub mod words_confirmation;
#[path = "../../../../shared/tests/scope"]
pub mod scope {
    pub mod scope_strategies;
}
#[path = "../../../../start/device/tests/support/agent_login_properties"]
pub mod agent_login_properties {
    pub mod login_steps;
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
    pub mod approver_desk;
    pub mod at_once;
    pub mod command_device;
    pub mod meddling_server;
}
#[path = "../../../../start/device/tests/support/business_rules"]
pub mod business_rules {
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
    pub mod shape_checks;
}
#[path = "../../../../start/device/tests/support/core_rules_properties"]
pub mod core_rules_properties {
    pub mod agent_choice_strategies;
    pub mod image_headers;
}
#[path = "../../../../start/device/tests/support/git_support/mod.rs"]
pub mod git_support;
#[path = "../../../../start/device/tests/support/json_texts/mod.rs"]
pub mod json_texts;
#[path = "../../../../start/device/tests/support/library_and_project_command_properties"]
pub mod library_and_project_command_properties {
    pub mod library_desk;
}
#[path = "../../../../start/device/tests/support/node"]
pub mod node {
    pub mod content_sealing_properties;
}
#[path = "../../../../start/device/tests/support/node_access_properties"]
pub mod node_access_properties {
    pub mod access_node;
}
#[path = "../../../../start/device/tests/support/parallel_creation/mod.rs"]
pub mod parallel_creation;
#[path = "../../../../start/device/tests/support/planted_programs/mod.rs"]
pub mod planted_programs;
#[path = "../../../../start/device/tests/support/process_and_cover_properties"]
pub mod process_and_cover_properties {
    pub mod process_support;
    pub mod target_folders;
}
#[path = "../../../../start/device/tests/support/process_survival/mod.rs"]
pub mod process_survival;
#[path = "../../../../start/device/tests/support/program_outcome_properties"]
pub mod program_outcome_properties {
    pub mod foreign_reaper;
}
#[path = "../../../../start/device/tests/support/protection_and_paths_properties"]
pub mod protection_and_paths_properties {
    pub mod hook_running;
}
pub mod requirements;
#[path = "../../../../start/device/tests/support/restricted_rerun/mod.rs"]
pub mod restricted_rerun;
pub mod runner;
#[path = "../../../../start/device/tests/support/runner_bridge_properties"]
pub mod runner_bridge_properties {
    pub mod runner_settings_samples;
    #[cfg(unix)]
    pub mod shell_desk;
}
#[path = "../../../../start/device/tests/support/runner_host_properties"]
pub mod runner_host_properties {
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
#[path = "../../../../start/device/tests/support/server_hosting_backup_properties"]
pub mod server_hosting_backup_properties {
    pub mod folder_locks;
    pub mod hosted_files;
}
pub mod server_properties;
#[path = "../../../../start/device/tests/support/shell_support/mod.rs"]
pub mod shell_support;
#[path = "../../../../start/device/tests/support/simulated_engine/mod.rs"]
pub mod simulated_engine;
#[path = "../../../../start/device/tests/support/swapped_links/mod.rs"]
pub mod swapped_links;
#[path = "../../../../start/device/tests/support/tampered_answer_properties"]
pub mod tampered_answer_properties {
    pub mod tampered_desk;
}
#[path = "../../../../start/device/tests/support/temporary_paths/mod.rs"]
pub mod temporary_paths;
#[path = "../../../../start/device/tests/support/terminal_screen_properties"]
pub mod terminal_screen_properties {
    pub mod terminal_code_strategies;
}
#[path = "../../../../start/device/tests/support/text_and_worktree_properties"]
pub mod text_and_worktree_properties {
    pub mod tool_events;
}
#[path = "../../../../start/device/tests/support/work_command_properties"]
pub mod work_command_properties {
    pub mod work_desk;
    pub mod workflow_desk;
}
