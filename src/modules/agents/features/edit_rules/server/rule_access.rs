use agon_shared::answering::ServerError;
use agon_shared::ids::{DeviceId, RuleId};
use agon_shared::scope::Scope;

use crate::agents::shared::{
    require_scope_saving, require_stored_scope_access,
};
use crate::devices::StoredState;

pub fn require_rule_change(
    state: &StoredState,
    device_id: &DeviceId,
    rule_id: RuleId,
) -> Result<(), ServerError> {
    let rule = state.rules.get(&rule_id);
    let rule = rule.ok_or(ServerError::NotFound("the rule"))?;
    require_stored_scope_access(state, device_id, &rule.scope)
}

pub fn require_rule_saving(
    state: &StoredState,
    device_id: &DeviceId,
    rule_id: RuleId,
    new_scope: &Scope,
) -> Result<(), ServerError> {
    let stored_rule = state.rules.get(&rule_id);
    let stored_scope = stored_rule.map(|rule| &rule.scope);
    require_scope_saving(state, device_id, stored_scope, new_scope)
}
