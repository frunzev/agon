#[cfg(feature = "runner")]
mod device;

#[cfg(all(feature = "runner", target_os = "linux"))]
pub use device::find_covers_in_place;
#[cfg(feature = "runner")]
pub use device::{
    AgentCommandError, AgentEvent, AgentLogLine, AgentOutputReader,
    AnswersByQuestion, CLAUDE_TOOLS, ClaudeControlCommand, ClaudeControlLine,
    ClaudeQuestion, ContainerGate, DetailKind, EgressProxy,
    GUARDS_LOCAL_PROCESSES, HOOKED_TOOLS_MATCHER, HiddenFolders,
    LocalProcessGuard, NetworkRemovals, PLACEHOLDER_FOLDER_NAME,
    PROJECT_FOLDER_OPTION, PermissionAnswerer, REFUSAL_REASON, RunGuard,
    SETTINGS_OPTION, ShownPicture, StepCommand, StepCommandError,
    SubscriptionProblem, ToolAnswer, ToolPermissionRequest, ToolUse,
    add_project_folders, add_protected_files_settings, build_agent_command,
    build_claude_control_command, build_step_command,
    choose_permission_answerer, choose_sandbox, container_home_directory,
    cover_protected_files, describe_agent_event_log_lines,
    describe_agent_log_lines, describe_protected_paths,
    describe_requested_action, enter_subscription, find_allowed_host,
    find_wanted_place, guard_local_process, guard_with_seatbelt,
    hide_protected_files, hides_from_local_processes, is_guarded,
    label_shell_command, limit_container_network, open_sandbox_for_step,
    read_claude_questions, read_control_line, read_first_line,
    read_text_field, relate_to_task_folder, remove_leftover_networks,
    seatbelt_hides_all, start_run_guard, write_interrupt_request,
    write_permission_answer, write_protected_files_hook,
    write_question_answers, write_user_message,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use device::{
    build_runner_configuration, choose_engine, describe_sandbox,
    hide_from_agents, pick_passed_environment,
};
