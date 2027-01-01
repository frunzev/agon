use agon_shared::content::{
    DiffLine, diff_lines, write_out_hidden_characters,
};
use agon_shared::encryption::SecurityError;
use serde::Serialize;

use crate::agents::features::edit_skills::Skill;
use crate::tasks::{ApprovalAction, ApprovalRequest, fingerprint_request};
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

const TAB: char = '\t';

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
    let changes = diff_lines(&current_instructions, proposed_instructions);
    Ok(Some(SkillChangeView {
        skill_name: show_every_character(&improved_skill.name),
        changes: changes.into_iter().map(show_hidden_characters).collect(),
    }))
}

fn show_hidden_characters(line: DiffLine) -> DiffLine {
    match line {
        DiffLine::Unchanged(text) => {
            DiffLine::Unchanged(show_every_character(&text))
        }
        DiffLine::Added(text) => DiffLine::Added(show_every_character(&text)),
        DiffLine::Removed(text) => {
            DiffLine::Removed(show_every_character(&text))
        }
    }
}

fn show_every_character(text: &str) -> String {
    write_out_hidden_characters(text, &[TAB])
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
