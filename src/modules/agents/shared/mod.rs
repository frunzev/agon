mod agent_catalog;
mod agent_choice;
mod agent_kind;
mod agent_kind_label;
mod agent_place;
#[cfg(feature = "runner")]
mod agent_programs;
mod agent_subscription;
#[cfg(feature = "device")]
mod device;
mod login_variables;
#[cfg(feature = "runner")]
mod runner;
mod runner_agents;
mod sandbox_kind;
#[cfg(feature = "server")]
mod server;
mod tool_activity;

pub use agent_catalog::{
    AGENT_CATALOG, AgentChoiceProblem, AgentOffer, OFFERED_AGENTS,
    check_agent_choice, find_agent_offer,
};
pub use agent_choice::{AgentChoice, AgentEffort, read_step_choice};
pub use agent_kind::AgentKind;
pub use agent_kind_label::{
    describe_agent_kind, find_labelled_agent, label_agent_kind,
};
pub use agent_place::{AgentPlace, choose_place, find_sandbox_place};
#[cfg(feature = "runner")]
pub use agent_programs::{CLAUDE_PROGRAM, CODEX_PROGRAM, GEMINI_PROGRAM};
pub use agent_subscription::{
    ExtraSubscription, ExtraSubscriptionNumber, describe_subscription,
};
#[cfg(feature = "device")]
pub use device::{SandboxSettings, log_left_out_item};
pub use login_variables::{API_KEY_VARIABLE, LONG_LIVED_TOKEN_VARIABLE};
#[cfg(feature = "runner")]
pub use runner::{
    AccountProblem, AccountState, AgentInput, AgentSandbox,
    CLAUDE_FOLDER_VARIABLE, CODEX_FOLDER_VARIABLE, CallLimits, ENGINE_PROGRAM,
    GEMINI_FOLDER_VARIABLE, KeptLogin, LoginForm, LoginOwner, MachineRemovals,
    PRIVATE_PLACES, PlaceholderMount, PublicGate, SANDBOX_HOME_DIRECTORY,
    SANDBOX_WORKSPACE_DIRECTORY, SUBSCRIPTIONS_FOLDER_NAME, SandboxEngine,
    SandboxError, SandboxMachine, WorkspaceMounts,
    build_subscription_environment, call_engine, call_engine_with_input,
    check_account, describe_exports, describe_proxy_variables,
    draw_from_engine, ensure_nothing_is_lent, ensure_valid_image, feed_engine,
    forget_logins, has_opened, holds_template, is_agent_removed,
    is_builder_sandbox, is_prepared, is_public_address, is_run_sandbox,
    keep_account, keep_secret, keeps_network_closed, lend_account,
    lends_nothing, list_kept_logins, list_sites, list_strict_settings,
    locate_engine_folder, locate_removal_mark, locate_subscription_folder,
    locate_task_folder_seen_by_agent, name_builder_sandbox, name_run_sandbox,
    open_sandbox, opens_only, place_in_sandbox, read_account_state,
    remove_leftover_machines, start_engine, start_in_place, stop_engine,
    works_in_folder,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use runner::{
    DEFAULT_ALLOWED_HOSTS, HostFacts, choose_local_image,
    detect_runner_settings, detect_sandbox, is_program_on_path,
    read_host_facts,
};
pub use runner_agents::{AgentLoginState, RunnerAgent};
pub use sandbox_kind::SandboxKind;
#[cfg(feature = "server")]
pub use server::{
    FOREIGN_ITEM, find_step_subscription, forget_projects_in_scopes,
    forget_skills_in_tasks, forget_workspace_in_scopes,
    is_seen_in_no_workspace, keep_runners_with_subscription, reaches_scope,
    reaches_workspaces, remove_library_seen_in_no_workspace,
    require_scope_saving, require_stored_scope_access,
    require_whole_availability, require_workflow_change,
};
pub use tool_activity::{
    FileChange, FileDiff, FileDiffKind, ToolCall, ToolOutput,
};
