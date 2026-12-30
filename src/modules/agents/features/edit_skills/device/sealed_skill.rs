use agon_shared::encryption::{
    WorkspaceKey, seal_shared_text, share_sealed_text,
};

use crate::agents::features::edit_skills::{Skill, SkillChange};
use crate::devices::NodeError;
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

pub fn seal_skill(
    workspace_keys: &[&WorkspaceKey],
    skill: &Skill,
) -> Result<Skill, NodeError> {
    let mut sealed_history = Vec::new();
    for change in &skill.history {
        let replaced = &change.replaced_instructions;
        sealed_history.push(SkillChange {
            replaced_instructions: seal_shared_text(workspace_keys, replaced)?,
            ..change.clone()
        });
    }
    Ok(Skill {
        instructions: seal_shared_text(workspace_keys, &skill.instructions)?,
        history: sealed_history,
        ..skill.clone()
    })
}

pub fn share_skill(
    workspace_key: &WorkspaceKey,
    sealed: &Skill,
    opened: &Skill,
) -> Result<Skill, NodeError> {
    let mut history = Vec::new();
    for (change, opened_change) in sealed.history.iter().zip(&opened.history) {
        history.push(SkillChange {
            replaced_instructions: share_sealed_text(
                workspace_key,
                &change.replaced_instructions,
                &opened_change.replaced_instructions,
            )?,
            ..change.clone()
        });
    }
    Ok(Skill {
        instructions: share_sealed_text(
            workspace_key,
            &sealed.instructions,
            &opened.instructions,
        )?,
        history,
        ..sealed.clone()
    })
}

pub fn open_skill(
    keyring: &WorkspaceKeyring,
    skill: &Skill,
) -> Result<Skill, UnreadableSealedText> {
    let mut opened_history = Vec::new();
    for change in &skill.history {
        let replaced = &change.replaced_instructions;
        opened_history.push(SkillChange {
            replaced_instructions: keyring.open_text(replaced)?,
            ..change.clone()
        });
    }
    Ok(Skill {
        instructions: keyring.open_text(&skill.instructions)?,
        history: opened_history,
        ..skill.clone()
    })
}
