#[cfg(any(feature = "device", feature = "runner"))]
mod device;
mod rules;
#[cfg(feature = "server")]
mod server;

use agon_shared::encryption::{ItemProof, SignedItem};
use agon_shared::ids::RuleId;
use agon_shared::scope::Scope;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(feature = "runner")]
pub use device::{
    AGENTS_FILE_NAME, AgentsFileError, merge_agents_markdown,
    restore_project_agents_file, write_agents_file,
};
#[cfg(feature = "device")]
pub use device::{
    RULE_COMMAND_NAMES, handle_rule_command, open_rule, seal_rule,
};
pub use rules::{
    RuleTitleProblem, render_agents_markdown, validate_rule_title,
};
#[cfg(feature = "server")]
pub use server::answer_requests;

pub const RULES: &str = "/rules";
pub const RULE: &str = "/rules/{rule_id}";
pub const RULE_ENABLED: &str = "/rules/{rule_id}/enabled";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: RuleId,
    pub title: String,
    pub details: String,
    pub scope: Scope,
    pub enabled: bool,
    pub added_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveRuleRequest {
    pub rule: Rule,
}

impl SignedItem for Rule {
    type Statement = Self;

    const DOMAIN: &'static str = "orchestration-rule-v1";

    fn id(&self) -> Uuid {
        self.id.0
    }

    fn statement(&self) -> Self {
        Self {
            added_at: DateTime::UNIX_EPOCH,
            proof: None,
            ..self.clone()
        }
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRuleEnabledRequest {
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
}
