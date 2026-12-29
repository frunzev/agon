use orchestration_core::identifiers::DeviceId;
use orchestration_core::library::{Skill, SkillChange};
use orchestration_core::scope::Scope;
use orchestration_security::sealing::only_adds_copies;

use crate::error::ServerError;
use crate::library_access::require_skill_access;
use crate::stored_state::StoredState;

const CHANGED_SKILL: &str =
    "a skill changed meanwhile, so create the workspace again";

pub fn share_skills(
    state: &mut StoredState,
    creator_id: &DeviceId,
    shared_skills: &[Skill],
) -> Result<(), ServerError> {
    for shared in shared_skills {
        require_skill_access(state, creator_id, shared.id)?;
        let stored = state.skills.get(&shared.id);
        let widened = stored
            .and_then(|stored| add_sealed_copies(stored, shared))
            .ok_or_else(|| ServerError::Conflict(CHANGED_SKILL.to_owned()))?;
        state.skills.insert(shared.id, widened);
    }
    Ok(())
}

fn add_sealed_copies(stored: &Skill, shared: &Skill) -> Option<Skill> {
    let is_same_length = stored.history.len() == shared.history.len();
    if stored.scope != Scope::everywhere() || !is_same_length {
        return None;
    }

    let mut history = Vec::new();
    for (change, shared_change) in stored.history.iter().zip(&shared.history) {
        history.push(SkillChange {
            replaced_instructions: take_shared_text(
                &change.replaced_instructions,
                &shared_change.replaced_instructions,
            )?,
            ..change.clone()
        });
    }
    Some(Skill {
        instructions: take_shared_text(
            &stored.instructions,
            &shared.instructions,
        )?,
        history,
        ..stored.clone()
    })
}

fn take_shared_text(stored_text: &str, shared_text: &str) -> Option<String> {
    only_adds_copies(stored_text, shared_text).then(|| shared_text.to_owned())
}
