use std::path::Path;

use agon_shared::ids::generate_uuid;
use agon_shared::processes::CommandSpecification;
use uuid::Uuid;

use super::container_mounts::volume_mount;
use super::container_options::{
    CONTAINER_HOME_DIRECTORY, CONTAINER_LOGIN_DIRECTORY, LOCKED_DOWN,
};
use super::container_shells::describe_engine_command;
use super::run_network_commands::describe_runner_label;
use super::sandbox::{ContainerEngine, ContainerSettings};
use crate::agents::shared::{
    AgentKind, ExtraSubscription, ExtraSubscriptionNumber, find_labelled_agent,
    label_agent_kind,
};

const NAME_START: &str = "agents-orchestration-login";
const NAME_SEPARATOR: char = '.';
const KEEPER_SCRIPT: &str = include_str!("login_keeper.js");
const FORMS: [LoginForm; 3] =
    [LoginForm::Token, LoginForm::ApiKey, LoginForm::Account];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginForm {
    Token,
    ApiKey,
    Account,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoginOwner {
    pub agent: AgentKind,
    pub subscription: Option<ExtraSubscriptionNumber>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoginVolume {
    pub owner: LoginOwner,
    pub form: LoginForm,
    pub kept_at: u64,
    identifier: Uuid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoginKeeping<'login> {
    GivenText,
    NewAccount { home_volume: &'login str },
    RenewedAccount { home_volume: &'login str },
}

impl LoginForm {
    #[must_use]
    pub const fn file_name(self) -> &'static str {
        match self {
            Self::Token => "token",
            Self::ApiKey => "api-key",
            Self::Account => "account",
        }
    }
}

impl LoginOwner {
    #[must_use]
    pub fn label(self) -> String {
        match self.subscription {
            Some(number) => {
                let agent = self.agent;
                ExtraSubscription { agent, number }.label()
            }
            None => label_agent_kind(self.agent).to_owned(),
        }
    }

    fn from_label(label: &str) -> Option<Self> {
        if let Some(extra) = ExtraSubscription::from_label(label) {
            return Some(Self {
                agent: extra.agent,
                subscription: Some(extra.number),
            });
        }
        let agent = find_labelled_agent(label)?;
        Some(Self {
            agent,
            subscription: None,
        })
    }
}

impl LoginVolume {
    #[must_use]
    pub fn name_new(owner: LoginOwner, form: LoginForm, kept_at: u64) -> Self {
        Self {
            owner,
            form,
            kept_at,
            identifier: generate_uuid(),
        }
    }

    #[must_use]
    pub fn volume_name(&self) -> String {
        let label = self.owner.label();
        let form = self.form.file_name();
        let kept_at = self.kept_at;
        let identifier = self.identifier;
        format!("{NAME_START}.{label}.{form}.{kept_at}.{identifier}")
    }

    #[must_use]
    pub fn read_name(name: &str) -> Option<Self> {
        let mut parts = name.split(NAME_SEPARATOR);
        let is_login = parts.next()? == NAME_START;
        let owner = LoginOwner::from_label(parts.next()?)?;
        let form_name = parts.next()?;
        let volume = Self {
            owner,
            form: FORMS
                .into_iter()
                .find(|form| form.file_name() == form_name)?,
            kept_at: parts.next()?.parse().ok()?,
            identifier: parts.next()?.parse().ok()?,
        };
        (is_login && volume.volume_name() == name).then_some(volume)
    }
}

#[must_use]
pub fn describe_login_search(
    engine: ContainerEngine,
    runner_data: &Path,
) -> CommandSpecification {
    let filter = format!("label={}", describe_runner_label(runner_data));
    let arguments = [
        "volume",
        "ls",
        "--filter",
        &filter,
        "--format",
        "{{.Name}}",
    ];
    describe_engine_command(engine, &arguments)
}

#[must_use]
pub fn describe_login_creation(
    engine: ContainerEngine,
    login: &LoginVolume,
    runner_data: &Path,
) -> CommandSpecification {
    let label = describe_runner_label(runner_data);
    let name = login.volume_name();
    let arguments = ["volume", "create", "--label", &label, &name];
    describe_engine_command(engine, &arguments)
}

#[must_use]
pub fn describe_volume_search(
    engine: ContainerEngine,
    volume: &str,
) -> CommandSpecification {
    let filter = format!("name={volume}");
    let arguments = ["volume", "ls", "--quiet", "--filter", &filter];
    describe_engine_command(engine, &arguments)
}

#[must_use]
pub fn describe_volume_removal(
    engine: ContainerEngine,
    volume: &str,
) -> CommandSpecification {
    describe_engine_command(engine, &["volume", "rm", "--force", volume])
}

#[must_use]
pub fn describe_login_keeping(
    container: &ContainerSettings,
    login: &LoginVolume,
    keeping: LoginKeeping<'_>,
) -> CommandSpecification {
    let login_mount =
        volume_mount(&login.volume_name(), CONTAINER_LOGIN_DIRECTORY);
    let (action, home_volume) = match keeping {
        LoginKeeping::GivenText => ("keep-text", None),
        LoginKeeping::NewAccount { home_volume } => {
            ("keep-account", Some(home_volume))
        }
        LoginKeeping::RenewedAccount { home_volume } => {
            ("renew-account", Some(home_volume))
        }
    };
    let home_mount = home_volume.map(|home_volume| {
        let mount = volume_mount(home_volume, CONTAINER_HOME_DIRECTORY);
        format!("{mount},readonly")
    });

    let mut arguments = vec!["run", "--rm", "--interactive"];
    arguments.extend(LOCKED_DOWN);
    arguments.extend(["--read-only", "--network", "none"]);
    arguments.extend(["--mount", &login_mount]);
    if let Some(home_mount) = &home_mount {
        arguments.extend(["--mount", home_mount]);
    }
    arguments.extend(["--entrypoint", "node", &container.image]);
    arguments.extend(["-e", KEEPER_SCRIPT, "--"]);
    arguments.extend([action, login.form.file_name()]);
    describe_engine_command(container.engine, &arguments)
}
