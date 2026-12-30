#[cfg(feature = "device")]
mod device;

#[cfg(all(feature = "device", feature = "runner"))]
pub use device::{
    AgentEnvironment, AgentLoginDesk, KnownLogins, LocalLogins, LoginOutcome,
    LoginProgress, LoginState, LoginTarget, RemovedLogin, SubscriptionFolders,
    choose_container_credential, decide_login_outcome, find_long_lived_token,
    handle_agent_login_command, hide_long_lived_tokens,
    interpret_login_answer, list_key_variables, list_runner_agents,
    log_unread_logins, pass_agent_credential, read_login_state,
    settle_left_logins,
};

#[cfg(feature = "device")]
pub use device::{
    API_KEY_VARIABLE, AgentCredential, AgentCredentialKind, AgentCredentials,
    LONG_LIVED_TOKEN_VARIABLE,
};

#[cfg(feature = "device")]
pub const AGENT_LOGIN_COMMAND_NAMES: [&str; 8] = [
    "agent_login_status",
    "start_agent_login",
    "read_agent_login",
    "type_agent_login",
    "stop_agent_login",
    "remove_agent_subscription",
    "save_agent_api_key",
    "forget_agent_credential",
];
