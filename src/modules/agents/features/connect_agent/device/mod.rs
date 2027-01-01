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
mod login_checks;
#[cfg(feature = "runner")]
mod login_logging;

#[cfg(feature = "runner")]
pub use agent_login::{
    AgentEnvironment, AgentLoginDesk, CheckedLogins, KnownLogins, LocalLogins,
    LoginOutcome, LoginProgress, LoginSandbox, LoginState, LoginTarget,
    RemovedLogin, SubscriptionFolders, decide_login_outcome,
    find_long_lived_token, hide_long_lived_tokens, interpret_login_answer,
    list_key_variables, read_login_state, settle_left_logins,
};
#[cfg(feature = "runner")]
pub use agent_login_commands::handle_agent_login_command;
#[cfg(feature = "runner")]
pub use agent_reporting::list_runner_agents;
#[cfg(feature = "runner")]
pub use login_checks::refresh_known_logins;
#[cfg(feature = "runner")]
pub use login_logging::log_unread_logins;

pub use agent_credentials::{
    AgentCredential, AgentCredentialKind, AgentCredentials,
};
