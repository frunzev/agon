use crate::agents::shared::{
    AgentKind, ExtraSubscription, ExtraSubscriptionNumber,
    find_labelled_agent, label_agent_kind,
};

const NAME_START: &str = "login";
const NAME_SEPARATOR: char = '.';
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
pub struct KeptLogin {
    pub owner: LoginOwner,
    pub form: LoginForm,
    pub kept_at: u64,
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

impl KeptLogin {
    #[must_use]
    pub fn sandbox_name(&self) -> String {
        let label = self.owner.label();
        let form = self.form.file_name();
        format!("{NAME_START}.{label}.{form}.{}", self.kept_at)
    }

    #[must_use]
    pub fn read_name(name: &str) -> Option<Self> {
        let mut parts = name.split(NAME_SEPARATOR);
        let is_login = parts.next()? == NAME_START;
        let owner = LoginOwner::from_label(parts.next()?)?;
        let form_name = parts.next()?;
        let login = Self {
            owner,
            form: FORMS
                .into_iter()
                .find(|form| form.file_name() == form_name)?,
            kept_at: parts.next()?.parse().ok()?,
        };
        (is_login && login.sandbox_name() == name).then_some(login)
    }
}
