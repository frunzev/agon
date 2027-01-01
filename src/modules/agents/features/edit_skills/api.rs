#[cfg(any(feature = "device", feature = "runner"))]
mod device;
mod rules;
#[cfg(feature = "server")]
mod server;

use agon_shared::encryption::{ItemProof, SignedItem};
use agon_shared::ids::{RunId, SkillId};
use agon_shared::scope::Scope;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[cfg(feature = "runner")]
pub use device::select_step_skills;
#[cfg(feature = "device")]
pub use device::{
    INSTRUCTIONS_KIND, SKILL_COMMAND_NAMES, SkillChangeView,
    describe_skill_change, find_instructions_proof,
    fingerprint_shown_approval, handle_skill_command,
    has_confirmed_instructions, open_skill, prove_again, seal_skill,
    share_skill, sign_skill,
};
pub use rules::{
    KEPT_SKILL_CHANGES, SKILL_IMPROVEMENT_END, SKILL_IMPROVEMENT_START,
    SkillImprovementProposal, SkillUndoProblem, describe_instruction_change,
    parse_skill_improvements, record_skill_change, undo_latest_agent_change,
};
#[cfg(feature = "server")]
pub use server::{
    answer_requests, require_skill_change, save_approved_improvement,
    share_skills,
};

pub const SKILLS: &str = "/skills";
pub const SKILL: &str = "/skills/{skill_id}";
pub const SKILL_IMPROVEMENTS: &str = "/skills/{skill_id}/improvements";
pub const SKILL_UNDO: &str = "/skills/{skill_id}/undo";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillUsage {
    Automatic,
    WhenChosen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillSource {
    BuiltIn,
    Created,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum SkillImprovement {
    #[default]
    Never,
    AskMe,
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SkillChangeOrigin {
    PersonEdit,
    ApprovedAgentRun { run_id: RunId },
    AutomaticAgentRun { run_id: RunId },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillChange {
    pub origin: SkillChangeOrigin,
    pub saved_at: DateTime<Utc>,
    pub replaced_instructions: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaced_proof: Option<ItemProof>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    pub id: SkillId,
    pub name: String,
    pub summary: String,
    pub instructions: String,
    pub scope: Scope,
    pub usage: SkillUsage,
    pub source: SkillSource,
    #[serde(default)]
    pub improvement: SkillImprovement,
    #[serde(default)]
    pub history: Vec<SkillChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions_proof: Option<ItemProof>,
}

impl SignedItem for Skill {
    type Statement = Self;

    const DOMAIN: &'static str = "orchestration-skill-v1";

    fn id(&self) -> Uuid {
        self.id.0
    }

    fn statement(&self) -> Self {
        Self {
            instructions: String::new(),
            source: SkillSource::Created,
            history: Vec::new(),
            proof: None,
            instructions_proof: None,
            ..self.clone()
        }
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoSkillChangeRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
}

#[derive(Clone, Debug)]
pub struct SkillInstructions {
    pub skill_id: SkillId,
    pub text: String,
    pub proof: Option<ItemProof>,
}

impl From<&Skill> for SkillInstructions {
    fn from(skill: &Skill) -> Self {
        Self {
            skill_id: skill.id,
            text: skill.instructions.clone(),
            proof: skill.instructions_proof.clone(),
        }
    }
}

impl SignedItem for SkillInstructions {
    type Statement = String;

    const DOMAIN: &'static str = "orchestration-skill-instructions-v2";

    fn id(&self) -> Uuid {
        self.skill_id.0
    }

    fn statement(&self) -> String {
        self.text.clone()
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AgentInstructions<'instructions>(
    pub &'instructions SkillInstructions,
);

impl SignedItem for AgentInstructions<'_> {
    type Statement = String;

    const DOMAIN: &'static str = "orchestration-agent-skill-instructions-v1";

    fn id(&self) -> Uuid {
        self.0.id()
    }

    fn statement(&self) -> String {
        self.0.statement()
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.0.proof()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveSkillRequest {
    pub skill: Skill,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ImproveSkillRequest {
    pub run_id: RunId,
    pub summary: String,
    pub instructions: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proof: Option<ItemProof>,
}
