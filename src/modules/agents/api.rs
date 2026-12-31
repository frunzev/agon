mod features;
mod shared;

#[cfg(feature = "server")]
use crate::devices::SharedServer;
#[cfg(feature = "server")]
use crate::workspaces::require_read_keys;
#[cfg(feature = "server")]
use axum::Router;

#[cfg(feature = "device")]
pub use crate::agents::features::choose_agent::{
    AGENT_CATALOG_COMMAND_NAMES, AGENT_PLACE_COMMAND_NAMES, ChosenOffers,
    PlaceOffer, StoredOffers, find_blocking_problem,
    handle_agent_catalog_command, handle_agent_place_command,
    normalize_offers,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::agents::features::choose_agent::{
    ENGINE_ANSWER_LIMIT, ImageProbeOutcome, build_local_image, check_offers,
    describe_image_problem, find_offered_engine, find_settings_place,
    list_offered_places, name_engine, offer_sandboxes, probe_local_image,
};
#[cfg(feature = "device")]
pub use crate::agents::features::connect_agent::{
    AGENT_LOGIN_COMMAND_NAMES, API_KEY_VARIABLE, AgentCredential,
    AgentCredentialKind, AgentCredentials, LONG_LIVED_TOKEN_VARIABLE,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::agents::features::connect_agent::{
    AgentEnvironment, AgentLoginDesk, CheckedLogins, KnownLogins, LocalLogins,
    LoginOutcome, LoginProgress, RemovedLogin, SubscriptionFolders,
    decide_login_outcome, find_long_lived_token, handle_agent_login_command,
    hide_long_lived_tokens, interpret_login_answer, list_key_variables,
    list_runner_agents, log_unread_logins, read_login_state,
    refresh_known_logins, settle_left_logins,
};
#[cfg(feature = "runner")]
pub use crate::agents::features::edit_rules::{
    AGENTS_FILE_NAME, AgentsFileError, merge_agents_markdown,
    restore_project_agents_file, write_agents_file,
};
pub use crate::agents::features::edit_rules::{
    RULE, RULE_ENABLED, RULES, Rule, RuleTitleProblem, SaveRuleRequest,
    SetRuleEnabledRequest, render_agents_markdown, validate_rule_title,
};
#[cfg(feature = "device")]
pub use crate::agents::features::edit_rules::{
    RULE_COMMAND_NAMES, handle_rule_command, open_rule, seal_rule,
};
#[cfg(feature = "runner")]
pub use crate::agents::features::edit_skills::select_step_skills;
pub use crate::agents::features::edit_skills::{
    ImproveSkillRequest, KEPT_SKILL_CHANGES, SKILL, SKILL_IMPROVEMENT_END,
    SKILL_IMPROVEMENT_START, SKILL_IMPROVEMENTS, SKILL_UNDO, SKILLS,
    SaveSkillRequest, Skill, SkillChange, SkillChangeOrigin, SkillImprovement,
    SkillImprovementProposal, SkillInstructions, SkillSource,
    SkillUndoProblem, SkillUsage, UndoSkillChangeRequest,
    describe_instruction_change, parse_skill_improvements,
    record_skill_change, undo_latest_agent_change,
};
#[cfg(feature = "device")]
pub use crate::agents::features::edit_skills::{
    SKILL_COMMAND_NAMES, SkillChangeView, describe_skill_change,
    fingerprint_shown_approval, handle_skill_command,
    has_confirmed_instructions, open_skill, seal_skill, share_skill,
    sign_skill,
};
#[cfg(feature = "server")]
pub use crate::agents::features::edit_skills::{
    require_skill_change, save_approved_improvement, share_skills,
};
#[cfg(feature = "runner")]
pub use crate::agents::features::run_agent::{
    AgentCommandError, AgentEvent, AgentLogLine, AgentOutputReader,
    AnswersByQuestion, ClaudeControlCommand, ClaudeControlLine,
    ClaudeQuestion, EgressProxy, GUARDS_LOCAL_PROCESSES, HOOKED_TOOLS_MATCHER,
    HiddenFolders, LocalProcessGuard, PLACEHOLDER_FOLDER_NAME,
    PROJECT_FOLDER_OPTION, PermissionAnswerer, REFUSAL_REASON, RunGuard,
    SETTINGS_OPTION, ShownPicture, StepCommand, StepCommandError,
    SubscriptionProblem, ToolAnswer, ToolPermissionRequest, ToolUse,
    add_project_folders, add_protected_files_settings, build_agent_command,
    build_claude_control_command, build_step_command,
    choose_permission_answerer, choose_sandbox, container_home_directory,
    cover_protected_files, describe_agent_event_log_lines,
    describe_agent_log_lines, describe_requested_action,
    disguise_configuration, disguise_git_folders, enter_subscription,
    find_allowed_host, forget_disguises, guard_local_process,
    guard_with_seatbelt, hide_protected_files, hides_from_local_processes,
    is_guarded, label_shell_command, open_sandbox_for_step,
    read_claude_questions, read_control_line, relate_to_task_folder,
    seatbelt_hides_all, start_run_guard, write_interrupt_request,
    write_permission_answer, write_protected_files_hook,
    write_question_answers, write_user_message,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::agents::features::run_agent::{
    build_runner_configuration, choose_engine, describe_sandbox,
    hide_from_agents, pick_passed_environment,
};
#[cfg(feature = "device")]
pub use crate::agents::features::talk_with_agon::{
    AGON_CHAT_COMMAND_NAMES, handle_agon_chat_command,
};
pub use crate::agents::shared::{
    AGENT_CATALOG, AgentChoice, AgentChoiceProblem, AgentEffort, AgentKind,
    AgentLoginState, AgentOffer, AgentPlace, ExtraSubscription,
    ExtraSubscriptionNumber, FileChange, FileDiff, FileDiffKind,
    OFFERED_AGENTS, RunnerAgent, SandboxKind, ToolCall, ToolOutput,
    check_agent_choice, choose_place, describe_agent_kind,
    describe_subscription, find_agent_offer, find_sandbox_place,
    label_agent_kind, read_step_choice,
};
#[cfg(feature = "runner")]
pub use crate::agents::shared::{
    AgentSandbox, CLAUDE_PROGRAM, CODEX_PROGRAM, CONTAINER_HOME_DIRECTORY,
    CONTAINER_LOGIN_DIRECTORY, CONTAINER_REPOSITORIES_DIRECTORY,
    CONTAINER_WORKSPACE_DIRECTORY, ContainerEngine, ContainerGate,
    ContainerMount, ContainerNetwork, ContainerSettings, GEMINI_PROGRAM,
    LOCKED_DOWN, LoginForm, LoginKeeping, LoginOwner, LoginVolume,
    MountedThing, NetworkRemovals, PlaceholderMount,
    SUBSCRIPTIONS_FOLDER_NAME, SandboxError, WorkspaceMounts,
    build_subscription_environment, describe_container_login,
    describe_container_removal, describe_container_search,
    describe_container_shell, describe_gate_connection, describe_gate_start,
    describe_login_creation, describe_login_keeping, describe_login_search,
    describe_network_creations, describe_network_removal,
    describe_network_search, describe_proxy_variables, describe_run_search,
    describe_volume_removal, describe_volume_search, ensure_valid_image,
    forget_logins, keep_account, keep_secret, limit_container_network,
    list_kept_logins, list_network_options, list_start_words,
    locate_removal_mark, locate_subscription_folder,
    locate_task_folder_seen_by_agent, remove_leftover_networks,
    wrap_in_sandbox, wrap_in_sandbox_keeping_input_open,
};
#[cfg(feature = "device")]
pub use crate::agents::shared::{
    ContainerEngineChoice, SandboxSettings, log_left_out_item,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::agents::shared::{
    HostFacts, choose_local_image, detect_container_sandbox,
    detect_runner_settings, read_host_facts,
};
#[cfg(feature = "server")]
pub use crate::agents::shared::{
    find_step_subscription, forget_projects_in_scopes,
    forget_workspace_in_scopes, is_seen_in_no_workspace,
    keep_runners_with_subscription, reaches_workspaces,
    remove_library_seen_in_no_workspace, require_whole_availability,
    require_workflow_change,
};

#[cfg(feature = "server")]
pub fn answer_requests(server: &SharedServer) -> Router<SharedServer> {
    let requests = features::edit_rules::answer_requests()
        .merge(features::edit_skills::answer_requests());
    require_read_keys(server, requests)
}
