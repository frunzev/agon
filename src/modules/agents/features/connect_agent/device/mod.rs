mod agent_credentials;

#[cfg(feature = "runner")]
mod agent_login;
mod agent_login_access;
#[cfg(feature = "runner")]
mod agent_login_commands;
#[cfg(feature = "runner")]
mod agent_login_status;
#[cfg(feature = "runner")]
mod agent_reporting;
#[cfg(feature = "runner")]
mod credential_passing;
#[cfg(feature = "runner")]
mod login_logging;

#[cfg(feature = "runner")]
pub use agent_login::{
    AgentEnvironment, AgentLoginDesk, KnownLogins, LocalLogins, LoginOutcome,
    LoginProgress, LoginState, LoginTarget, RemovedLogin, SubscriptionFolders,
    decide_login_outcome, find_long_lived_token, hide_long_lived_tokens,
    interpret_login_answer, list_key_variables, read_login_state,
    settle_left_logins,
};
#[cfg(feature = "runner")]
pub use agent_login_commands::handle_agent_login_command;
#[cfg(feature = "runner")]
pub use agent_reporting::list_runner_agents;
#[cfg(feature = "runner")]
pub use credential_passing::{
    choose_container_credential, pass_agent_credential,
};
#[cfg(feature = "runner")]
pub use login_logging::log_unread_logins;

pub use agent_credentials::{
    API_KEY_VARIABLE, AgentCredential, AgentCredentialKind, AgentCredentials,
    LONG_LIVED_TOKEN_VARIABLE,
};
