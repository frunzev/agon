use agon_shared::answering::ServerError;
use agon_shared::ids::{DeviceId, SkillId};
use agon_shared::scope::Scope;

use crate::agents::features::edit_skills::Skill;
use crate::agents::shared::{
    FOREIGN_ITEM, reaches_scope, require_scope_saving,
    require_stored_scope_access,
};
use crate::devices::StoredState;

pub fn require_skill_access(
    state: &StoredState,
    device_id: &DeviceId,
    skill_id: SkillId,
) -> Result<(), ServerError> {
    let skill = find_skill(state, skill_id)?;
    if reaches_scope(state, device_id, &skill.scope) {
        return Ok(());
    }
    Err(FOREIGN_ITEM)
}

pub fn require_skill_change(
    state: &StoredState,
    device_id: &DeviceId,
    skill_id: SkillId,
) -> Result<(), ServerError> {
    let skill = find_skill(state, skill_id)?;
    require_stored_scope_access(state, device_id, &skill.scope)
}

pub fn require_skill_saving(
    state: &StoredState,
    device_id: &DeviceId,
    skill_id: SkillId,
    new_scope: &Scope,
) -> Result<(), ServerError> {
    let stored_skill = state.skills.get(&skill_id);
    let stored_scope = stored_skill.map(|skill| &skill.scope);
    require_scope_saving(state, device_id, stored_scope, new_scope)
}

fn find_skill(
    state: &StoredState,
    skill_id: SkillId,
) -> Result<&Skill, ServerError> {
    let skill = state.skills.get(&skill_id);
    skill.ok_or(ServerError::NotFound("the skill"))
}
