#[cfg(feature = "device")]
mod device;

#[cfg(all(feature = "device", feature = "runner"))]
pub use device::{
    AgentEnvironment, AgentLoginDesk, CheckedLogins, KnownLogins, LocalLogins,
    LoginOutcome, LoginProgress, LoginSandbox, LoginState, LoginTarget,
    RemovedLogin, SubscriptionFolders, decide_login_outcome,
    find_long_lived_token, handle_agent_login_command, hide_long_lived_tokens,
    interpret_login_answer, list_key_variables, list_runner_agents,
    log_unread_logins, read_login_state, refresh_known_logins,
    settle_left_logins,
};

#[cfg(feature = "device")]
pub use device::{AgentCredential, AgentCredentialKind, AgentCredentials};

#[cfg(feature = "device")]
pub const AGENT_LOGIN_COMMAND_NAMES: [&str; 7] = [
    "agent_login_status",
    "start_agent_login",
    "read_agent_login",
    "type_agent_login",
    "stop_agent_login",
    "remove_agent_subscription",
    "save_agent_api_key",
];
