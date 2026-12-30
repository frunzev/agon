#[cfg(any(feature = "device", feature = "runner"))]
mod device;
mod rules;
#[cfg(feature = "server")]
mod server;

use agon_shared::ids::{RunId, SkillId};
use agon_shared::scope::Scope;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[cfg(feature = "runner")]
pub use device::select_step_skills;
#[cfg(feature = "device")]
pub use device::{
    SKILL_COMMAND_NAMES, SkillChangeView, describe_skill_change,
    fingerprint_shown_approval, handle_skill_command, open_skill, seal_skill,
    share_skill,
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
}
