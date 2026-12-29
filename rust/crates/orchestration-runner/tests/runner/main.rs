mod access_checking_server;
mod agent_ending_execution_tests;
mod agents_file_tests;
mod approval_execution_tests;
mod approval_level_execution_tests;
mod approval_notes_tests;
mod approval_strategies;
mod assignment_prompt_tests;
mod assignments;
mod attached_file_placing_properties;
mod branch_fetching_properties;
mod captured_log;
mod change_commit_execution_tests;
mod chat_messages;
mod claude_runs;
mod committed_work_properties;
mod configuration_tests;
mod container_execution_tests;
#[cfg(target_os = "macos")]
mod container_gate_properties;
mod delivered_message_properties;
mod earlier_rounds_prompt_tests;
mod ended_process_properties;
mod event_queries;
mod executor_support;
mod fake_agent;
mod fake_agent_lines;
mod fake_server;
mod fan_out_execution_tests;
mod fan_out_runs;
mod file_change_properties;
mod file_change_support;
mod file_opening_properties;
mod file_version_properties;
mod folder_sharing_execution_tests;
mod follow_up_execution_tests;
#[cfg(target_os = "macos")]
mod gated_agents;
mod git_push_tests;
mod git_support;
#[cfg(target_os = "macos")]
mod guarded_file_properties;
mod held_agents;
mod held_files;
mod late_commit_execution_tests;
mod left_traces;
mod leftover_changes;
mod leftover_cleanup_tests;
mod live_message_execution_tests;
mod local_folder_execution_tests;
mod loop_round_execution_tests;
mod loop_runs;
mod lost_conversation_properties;
mod mix_execution;
mod nested_repository_properties;
mod newer_commits_execution_tests;
mod newer_commits_properties;
#[cfg(target_os = "macos")]
mod other_runner;
mod outcome_execution_tests;
mod outcome_request_properties;
mod output_relay_tests;
mod page_desk;
mod page_opening_properties;
mod patch_text_properties;
mod permission_execution_tests;
mod person_messages;
mod personal_git_settings_properties;
mod picture_saving_properties;
mod place_execution_tests;
mod planted_git_properties;
mod project_folder_command_properties;
mod protected_execution_tests;
mod protected_step_command_tests;
mod push_decision_tests;
mod push_merging_execution_tests;
mod push_request_truth_properties;
mod pushed_commit_merging_properties;
mod question_asking_properties;
mod quiet_server_execution;
mod recorded_state;
mod repository_access_properties;
mod rule_removal_tests;
mod run_execution_tests;
#[cfg(target_os = "macos")]
mod run_guard_properties;
mod run_mixes;
#[cfg(target_os = "macos")]
mod run_network_properties;
mod run_preparation_tests;
mod run_report_properties;
mod runner_end_properties;
mod runner_endings;
mod runner_loop_failure_tests;
#[cfg(target_os = "macos")]
mod runner_loop_power_tests;
mod runner_loop_runs;
mod runner_loop_tests;
mod runner_order_properties;
mod runner_tests;
mod sandbox_choice_tests;
mod saved_work_joining_properties;
mod saved_work_taking_execution_tests;
mod scripted_agent;
mod server_refusal_execution_tests;
mod server_refusals;
mod server_rules;
mod shared_tasks;
mod shared_worktree_execution_tests;
mod silent_git_server;
mod silent_push_properties;
mod skill_improvement_execution_tests;
mod skill_selection_tests;
mod step_command_support;
mod step_command_tests;
mod step_opening_properties;
mod step_outcome_tests;
mod step_plan_tests;
mod step_prompt_tests;
mod stopped_agent_properties;
mod subscription_sandbox_properties;
mod support;
mod time_limit_properties;
mod turn_choice_execution_tests;
mod turn_choice_properties;
mod uncommitted_changes_tests;
mod unfinished_work_execution_tests;
mod unfinished_work_tests;
mod user_message_watch_tests;
mod waiting_push_execution_tests;
mod whole_history_properties;
mod workflow_execution_tests;
mod workflows;
mod working_steps_tests;
mod workspace_run_tests;
mod worktree_failure_tests;
mod worktree_isolation_tests;
mod worktree_request_tests;

#[path = "../../../orchestration-hub/tests/planted_programs/mod.rs"]
mod planted_programs;
#[path = "../../../orchestration-hub/tests/process_survival/process_life.rs"]
mod process_life;
#[path = "../../../orchestration-hub/tests/restricted_rerun/mod.rs"]
mod restricted_rerun;
#[path = "../../../orchestration-hub/tests/shell_support/mod.rs"]
mod shell_support;
#[cfg(target_os = "macos")]
#[path = "../../../orchestration-hub/tests/simulated_engine/mod.rs"]
mod simulated_engine;
#[path = "../speech_relay_properties/mod.rs"]
mod speech_relay_properties;
#[path = "../../../orchestration-hub/tests/swapped_links/mod.rs"]
mod swapped_links;
