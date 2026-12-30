use agon_shared::content::{DiffLine, diff_lines};
use agon_shared::encryption::SecurityError;
use serde::Serialize;

use crate::agents::features::edit_skills::Skill;
use crate::tasks::{ApprovalAction, ApprovalRequest, fingerprint_request};
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

#[derive(Debug, Serialize)]
pub struct SkillChangeView {
    skill_name: String,
    changes: Vec<DiffLine>,
}

pub fn describe_skill_change(
    keyring: &WorkspaceKeyring,
    opened_action: &ApprovalAction,
    sealed_skills: &[Skill],
) -> Result<Option<SkillChangeView>, UnreadableSealedText> {
    let ApprovalAction::ImproveSkill {
        proposed_instructions,
        ..
    } = opened_action
    else {
        return Ok(None);
    };
    let Some(improved_skill) =
        find_improved_skill(opened_action, sealed_skills)
    else {
        return Ok(None);
    };

    let current_instructions =
        keyring.open_text(&improved_skill.instructions)?;
    Ok(Some(SkillChangeView {
        skill_name: improved_skill.name.clone(),
        changes: diff_lines(&current_instructions, proposed_instructions),
    }))
}

pub fn fingerprint_shown_approval(
    approval: &ApprovalRequest,
    sealed_skills: &[Skill],
) -> Result<String, SecurityError> {
    match find_improved_skill(&approval.action, sealed_skills) {
        Some(skill) => {
            fingerprint_request(approval, &[&skill.name, &skill.instructions])
        }
        None => fingerprint_request(approval, &[]),
    }
}

fn find_improved_skill<'skills>(
    action: &ApprovalAction,
    sealed_skills: &'skills [Skill],
) -> Option<&'skills Skill> {
    let ApprovalAction::ImproveSkill { skill_id, .. } = action else {
        return None;
    };
    sealed_skills.iter().find(|skill| skill.id == *skill_id)
}
