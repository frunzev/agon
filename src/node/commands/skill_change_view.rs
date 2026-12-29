use agon_modules::workspaces::{UnreadableSealedText, WorkspaceKeyring};
use orchestration_core::approval::ApprovalAction;
use orchestration_core::document_diff::{DiffLine, diff_lines};
use orchestration_core::library::Skill;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub(super) struct SkillChangeView {
    skill_name: String,
    changes: Vec<DiffLine>,
}

pub(super) fn describe_skill_change(
    keyring: &WorkspaceKeyring,
    opened_action: &ApprovalAction,
    sealed_skills: &[Skill],
) -> Result<Option<SkillChangeView>, UnreadableSealedText> {
    let ApprovalAction::ImproveSkill {
        skill_id,
        proposed_instructions,
        ..
    } = opened_action
    else {
        return Ok(None);
    };
    let improved_skill =
        sealed_skills.iter().find(|skill| skill.id == *skill_id);
    let Some(improved_skill) = improved_skill else {
        return Ok(None);
    };

    let current_instructions =
        keyring.open_text(&improved_skill.instructions)?;
    Ok(Some(SkillChangeView {
        skill_name: improved_skill.name.clone(),
        changes: diff_lines(&current_instructions, proposed_instructions),
    }))
}
