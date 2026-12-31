mod container;
mod container_run;
#[cfg(feature = "device")]
mod host_detection;
mod subscription_folders;
mod workspace_mounts;

pub use container::{
    AgentSandbox, CONTAINER_HOME_DIRECTORY, CONTAINER_LOGIN_DIRECTORY,
    ContainerEngine, ContainerNetwork, ContainerSettings, LOCKED_DOWN,
    LoginForm, LoginKeeping, LoginOwner, LoginVolume, SandboxError,
    describe_container_login, describe_container_removal,
    describe_container_search,
    describe_container_shell, describe_gate_connection, describe_gate_start,
    describe_login_creation, describe_login_keeping, describe_login_search,
    describe_network_creations, describe_network_removal,
    describe_network_search, describe_proxy_variables, describe_run_search,
    describe_volume_removal, describe_volume_search, ensure_valid_image,
    list_network_options, list_start_words, wrap_in_sandbox,
    wrap_in_sandbox_keeping_input_open,
};
pub use container_run::{
    ContainerGate, NetworkRemovals, forget_logins, keep_account, keep_secret,
    limit_container_network, list_kept_logins, remove_leftover_networks,
};
#[cfg(feature = "device")]
pub use host_detection::{
    DEFAULT_ALLOWED_HOSTS, HostFacts, choose_local_image,
    detect_container_sandbox, detect_runner_settings, is_program_on_path,
    read_host_facts,
};
pub use subscription_folders::{
    CLAUDE_FOLDER_VARIABLE, CODEX_FOLDER_VARIABLE, GEMINI_FOLDER_VARIABLE,
    SUBSCRIPTIONS_FOLDER_NAME, build_subscription_environment,
    is_agent_removed, locate_removal_mark, locate_subscription_folder,
};
pub use workspace_mounts::{
    CONTAINER_REPOSITORIES_DIRECTORY, CONTAINER_WORKSPACE_DIRECTORY,
    ContainerMount, MountedThing, PlaceholderMount, WorkspaceMounts,
    locate_task_folder_seen_by_agent,
};
