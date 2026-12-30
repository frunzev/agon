mod agent_event;

mod command;
#[cfg(feature = "device")]
mod configuration_building;
mod container;
mod guard;
mod hiding;
mod output;
mod questions;

pub use command::{
    AgentCommandError, ClaudeControlCommand, PROJECT_FOLDER_OPTION,
    PermissionAnswerer, StepCommand, StepCommandError, SubscriptionProblem,
    add_project_folders, build_agent_command, build_claude_control_command,
    build_step_command, choose_permission_answerer, choose_sandbox,
    enter_subscription, find_wanted_place, hide_protected_files,
    open_sandbox_for_step,
};
#[cfg(feature = "device")]
pub use configuration_building::{
    build_runner_configuration, choose_engine, describe_sandbox,
    hide_from_agents, pick_passed_environment,
};
pub use container::{
    ContainerGate, NetworkRemovals, limit_container_network,
    remove_leftover_networks,
};
pub use guard::{
    EgressProxy, GUARDS_LOCAL_PROCESSES, HiddenFolders, LocalProcessGuard,
    RunGuard, find_allowed_host, guard_local_process, guard_with_seatbelt,
    hides_from_local_processes, is_guarded, start_run_guard,
};
#[cfg(target_os = "linux")]
pub use hiding::find_covers_in_place;
pub use hiding::{
    HOOKED_TOOLS_MATCHER, PLACEHOLDER_FOLDER_NAME, REFUSAL_REASON,
    SETTINGS_OPTION, add_protected_files_settings, container_home_directory,
    cover_protected_files, describe_protected_paths, seatbelt_hides_all,
    write_protected_files_hook,
};
pub use output::{
    AgentLogLine, AgentOutputReader, CLAUDE_TOOLS, DetailKind,
    describe_agent_event_log_lines, describe_agent_log_lines,
    label_shell_command, read_first_line, read_text_field,
    relate_to_task_folder,
};
pub use questions::{
    AnswersByQuestion, ClaudeControlLine, ClaudeQuestion,
    ToolPermissionRequest, describe_requested_action, read_claude_questions,
    read_control_line, write_interrupt_request, write_permission_answer,
    write_question_answers, write_user_message,
};

pub use agent_event::{AgentEvent, ShownPicture, ToolAnswer, ToolUse};
