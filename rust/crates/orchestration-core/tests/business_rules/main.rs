mod agent_kind_label_tests;
mod agent_place_tests;
mod agents_markdown_tests;
mod approval_levels_tests;
mod approval_policy_tests;
mod branch_document_tests;
mod branching_strategies;
mod create_run_tests;
mod document_diff_tests;
mod drawn_step_overlap;
mod entity_strategies;
mod fan_out_join_tests;
mod fork_layout_tests;
mod local_folder_tests;
mod naming_tests;
mod new_folder_name_tests;
mod numbered_skills;
mod protected_files_strategies;
mod protected_files_tests;
mod protected_path_tests;
mod repository_address_tests;
mod repository_file_tests;
mod repository_path_tests;
mod rerunning_loop_tests;
mod routing_fixtures;
mod run_fixtures;
mod run_link_tests;
mod run_routing_tests;
mod runner_matching_tests;
mod schedule_rules_tests;
mod scope_rules_tests;
mod server_group_tests;
mod server_keeping_tests;
mod skill_history_tests;
mod skill_improvement_tests;
mod skill_samples;
mod step_outcome_tests;
mod step_result_tests;
mod step_status_tests;
mod task_place_tests;
mod task_summary_tests;
mod workflow_document_tests;
mod workflow_graph_tests;
mod workflow_layout_tests;
mod workflow_loop_tests;
mod workflow_strategies;

#[path = "../rule_samples/all_weekdays.rs"]
mod all_weekdays;
#[path = "../core_rules_properties/mod.rs"]
mod core_rules_properties;
#[path = "../rule_samples/everywhere_rule.rs"]
mod everywhere_rule;
#[path = "../fork_lane_layout_properties/mod.rs"]
mod fork_lane_layout_properties;
#[path = "../layout_and_yaml_properties/mod.rs"]
mod layout_and_yaml_properties;
#[path = "../repository_address_rules_properties/mod.rs"]
mod repository_address_rules_properties;
#[path = "../repository_and_run_properties/mod.rs"]
mod repository_and_run_properties;
#[path = "../run_engine_fix_properties/mod.rs"]
mod run_engine_fix_properties;
#[path = "../schedule_scope_task_properties/mod.rs"]
mod schedule_scope_task_properties;
#[path = "../task_summary_table_properties/mod.rs"]
mod task_summary_table_properties;
#[path = "../rule_samples/white_space_runs.rs"]
mod white_space_runs;
#[path = "../workflow_graph_properties/mod.rs"]
mod workflow_graph_properties;
#[path = "../workflow_signing_gap_properties/mod.rs"]
mod workflow_signing_gap_properties;
