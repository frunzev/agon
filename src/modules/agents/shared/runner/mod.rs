mod docker_sandbox;
mod docker_sandbox_run;
#[cfg(feature = "device")]
mod host_detection;
mod proxy_variables;
mod subscription_folders;
mod workspace_mounts;

pub use docker_sandbox::{
    AccountProblem, AccountState, AgentInput, AgentSandbox, ENGINE_PROGRAM,
    KeptLogin, LoginForm, LoginOwner, PRIVATE_PLACES, SANDBOX_HOME_DIRECTORY,
    SANDBOX_WORKSPACE_DIRECTORY, SandboxEngine, SandboxError, check_account,
    describe_exports, ensure_valid_image, has_opened, holds_template,
    is_builder_sandbox, is_run_sandbox, keeps_network_closed, lend_account,
    lends_nothing, list_sites, list_strict_settings, locate_engine_folder,
    name_builder_sandbox, name_run_sandbox, opens_only, read_account_state,
    start_in_place, works_in_folder,
};
pub use docker_sandbox_run::{
    CallLimits, MachineRemovals, PublicGate, SandboxMachine, call_engine,
    call_engine_with_input, draw_from_engine, ensure_nothing_is_lent,
    feed_engine, forget_logins, is_prepared, is_public_address, keep_account,
    keep_secret, list_kept_logins, open_sandbox, place_in_sandbox,
    remove_leftover_machines, start_engine, stop_engine,
};
#[cfg(feature = "device")]
pub use host_detection::{
    DEFAULT_ALLOWED_HOSTS, HostFacts, choose_local_image,
    detect_runner_settings, detect_sandbox, is_program_on_path,
    read_host_facts,
};
pub use proxy_variables::describe_proxy_variables;
pub use subscription_folders::{
    CLAUDE_FOLDER_VARIABLE, CODEX_FOLDER_VARIABLE, GEMINI_FOLDER_VARIABLE,
    SUBSCRIPTIONS_FOLDER_NAME, build_subscription_environment,
    is_agent_removed, locate_removal_mark, locate_subscription_folder,
};
pub use workspace_mounts::{
    PlaceholderMount, WorkspaceMounts, locate_task_folder_seen_by_agent,
};
