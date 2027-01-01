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
    SandboxReadiness, check_offers, describe_sandbox_problem,
    find_offered_engine, find_settings_place, list_offered_places,
    offer_sandboxes, prepare_sandbox, probe_sandbox,
};
#[cfg(feature = "device")]
pub use crate::agents::features::connect_agent::{
    AGENT_LOGIN_COMMAND_NAMES, AgentCredential, AgentCredentialKind,
    AgentCredentials,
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
    AgentInstructions, ImproveSkillRequest, KEPT_SKILL_CHANGES, SKILL,
    SKILL_IMPROVEMENT_END, SKILL_IMPROVEMENT_START, SKILL_IMPROVEMENTS,
    SKILL_UNDO, SKILLS, SaveSkillRequest, Skill, SkillChange,
    SkillChangeOrigin, SkillImprovement, SkillImprovementProposal,
    SkillInstructions, SkillSource, SkillUndoProblem, SkillUsage,
    UndoSkillChangeRequest, describe_instruction_change,
    parse_skill_improvements, record_skill_change, undo_latest_agent_change,
};
#[cfg(feature = "device")]
pub use crate::agents::features::edit_skills::{
    INSTRUCTIONS_KIND, SKILL_COMMAND_NAMES, SkillChangeView,
    describe_skill_change, find_instructions_proof,
    fingerprint_shown_approval, handle_skill_command,
    has_confirmed_instructions, open_skill, prove_again, seal_skill,
    share_skill, sign_skill,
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
    HiddenFolders, LocalProcessGuard, PROJECT_FOLDER_OPTION,
    PermissionAnswerer, REFUSAL_REASON, RunGuard, SETTINGS_OPTION,
    ShownPicture, StepCommand, StepCommandError, SubscriptionProblem,
    ToolAnswer, ToolPermissionRequest, ToolUse, add_project_folders,
    add_protected_files_settings, build_agent_command,
    build_claude_control_command, build_step_command,
    choose_permission_answerer, choose_sandbox,
    describe_agent_event_log_lines, describe_agent_log_lines,
    describe_requested_action, enter_subscription, find_allowed_host,
    guard_local_process, guard_with_seatbelt, hides_from_local_processes,
    is_guarded, label_shell_command, open_sandbox_for_step,
    read_claude_questions, read_control_line, relate_to_task_folder,
    seatbelt_hides_all, start_run_guard, write_interrupt_request,
    write_permission_answer, write_protected_files_hook,
    write_question_answers, write_user_message,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::agents::features::run_agent::{
    build_runner_configuration, describe_sandbox, hide_from_agents,
    pick_passed_environment,
};
#[cfg(feature = "device")]
pub use crate::agents::features::talk_with_agon::{
    AGON_CHAT_COMMAND_NAMES, handle_agon_chat_command,
};
pub use crate::agents::shared::{
    AGENT_CATALOG, API_KEY_VARIABLE, AgentChoice, AgentChoiceProblem,
    AgentEffort, AgentKind, AgentLoginState, AgentOffer, AgentPlace,
    ExtraSubscription, ExtraSubscriptionNumber, FileChange, FileDiff,
    FileDiffKind, LONG_LIVED_TOKEN_VARIABLE, OFFERED_AGENTS, RunnerAgent,
    SandboxKind, ToolCall, ToolOutput, check_agent_choice, choose_place,
    describe_agent_kind, describe_subscription, find_agent_offer,
    find_sandbox_place, label_agent_kind, read_step_choice,
};
#[cfg(feature = "runner")]
pub use crate::agents::shared::{
    AccountProblem, AccountState, AgentInput, AgentSandbox, CLAUDE_PROGRAM,
    CODEX_PROGRAM, CallLimits, ENGINE_PROGRAM, GEMINI_PROGRAM, KeptLogin,
    LoginForm, LoginOwner, MachineRemovals, PRIVATE_PLACES, PlaceholderMount,
    PublicGate, SANDBOX_HOME_DIRECTORY, SANDBOX_WORKSPACE_DIRECTORY,
    SUBSCRIPTIONS_FOLDER_NAME, SandboxEngine, SandboxError, SandboxMachine,
    WorkspaceMounts, build_subscription_environment, call_engine,
    call_engine_with_input, check_account, describe_exports,
    describe_proxy_variables, draw_from_engine, ensure_nothing_is_lent,
    ensure_valid_image, feed_engine, forget_logins, has_opened,
    holds_template, is_builder_sandbox, is_public_address, is_run_sandbox,
    keep_account, keep_secret, keeps_network_closed, lend_account,
    lends_nothing, list_kept_logins, list_sites, list_strict_settings,
    locate_engine_folder, locate_removal_mark, locate_subscription_folder,
    locate_task_folder_seen_by_agent, name_builder_sandbox, name_run_sandbox,
    open_sandbox, opens_only, place_in_sandbox, read_account_state,
    remove_leftover_machines, start_engine, start_in_place, stop_engine,
    works_in_folder,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::agents::shared::{
    HostFacts, choose_local_image, detect_runner_settings, detect_sandbox,
    read_host_facts,
};
#[cfg(feature = "device")]
pub use crate::agents::shared::{SandboxSettings, log_left_out_item};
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
