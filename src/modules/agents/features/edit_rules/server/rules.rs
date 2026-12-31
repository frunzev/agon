use agon_shared::answering::{
    PathValue, ServerError, SignedRequest, parse_json_body,
};
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::RuleId;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use uuid::Uuid;

use super::rule_access::{require_rule_change, require_rule_saving};
use crate::agents::features::edit_rules::rules::validate_rule_title;
use crate::agents::features::edit_rules::{
    Rule, SaveRuleRequest, SetRuleEnabledRequest,
};
use crate::agents::shared::reaches_scope;
use crate::devices::{SharedServer, StoredState};

pub async fn list_rules(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Rule>>, ServerError> {
    let caller_id = &request.caller.device_id;
    let rules = server.read(|state| {
        let visible_rules = state
            .rules
            .values()
            .filter(|rule| reaches_scope(state, caller_id, &rule.scope));
        Ok(visible_rules.cloned().collect())
    });
    Ok(Json(rules?))
}

pub async fn save_rule(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Rule>, ServerError> {
    let save_request = read_rule_request(&request)?;
    let caller_id = &request.caller.device_id;
    let rule = server.apply(caller_id, |state, _now| {
        let rule = &save_request.rule;
        require_rule_saving(state, caller_id, rule.id, &rule.scope)?;
        Ok(store_rule(state, rule))
    });
    Ok(Json(rule?))
}

pub async fn set_rule_enabled(
    State(server): State<SharedServer>,
    PathValue(rule_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Rule>, ServerError> {
    request.caller.require_client()?;
    let toggle: SetRuleEnabledRequest = parse_json_body(&request.body)?;
    let rule_id = RuleId(rule_uuid);
    let caller_id = &request.caller.device_id;
    let rule = server.apply(caller_id, |state, _now| {
        require_rule_change(state, caller_id, rule_id)?;
        switch_rule(state, rule_id, &toggle)
    })?;
    Ok(Json(rule))
}

pub async fn update_rule(
    State(server): State<SharedServer>,
    PathValue(rule_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Rule>, ServerError> {
    let save_request = read_rule_request(&request)?;
    let rule_id = RuleId(rule_uuid);
    let caller_id = &request.caller.device_id;
    let rule = server.apply(caller_id, |state, _now| {
        let rule = &save_request.rule;
        require_rule_saving(state, caller_id, rule_id, &rule.scope)?;
        replace_rule(state, rule_id, rule)
    })?;
    Ok(Json(rule))
}

pub async fn delete_rule(
    State(server): State<SharedServer>,
    PathValue(rule_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<StatusCode, ServerError> {
    request.caller.require_client()?;
    let rule_id = RuleId(rule_uuid);
    let caller_id = &request.caller.device_id;
    server.apply(caller_id, |state, _now| {
        require_rule_change(state, caller_id, rule_id)?;
        remove_rule(state, rule_id)
    })?;
    Ok(StatusCode::NO_CONTENT)
}

fn read_rule_request(
    request: &SignedRequest,
) -> Result<SaveRuleRequest, ServerError> {
    request.caller.require_client()?;
    let save_request: SaveRuleRequest = parse_json_body(&request.body)?;
    validate_rule_title(&save_request.rule.title)?;
    Ok(save_request)
}

fn store_rule(state: &mut StoredState, rule: &Rule) -> Change<Rule> {
    let is_new = !state.rules.contains_key(&rule.id);
    state.rules.insert(rule.id, rule.clone());
    let verb = if is_new { "Added" } else { "Changed" };
    let event_text = format!("{verb} rule {}", rule.title);
    Change::recorded(rule.clone(), ChangeTopic::Rules, event_text)
}

fn switch_rule(
    state: &mut StoredState,
    rule_id: RuleId,
    toggle: &SetRuleEnabledRequest,
) -> Result<Change<Rule>, ServerError> {
    let enabled = toggle.enabled;
    let rule = state
        .rules
        .get_mut(&rule_id)
        .ok_or(ServerError::NotFound("the rule"))?;
    rule.enabled = enabled;
    rule.proof.clone_from(&toggle.proof);
    let switched = rule.clone();
    let verb = if enabled { "Turned on" } else { "Turned off" };
    let event_text = format!("{verb} rule {}", switched.title);
    Ok(Change::recorded(switched, ChangeTopic::Rules, event_text))
}

fn replace_rule(
    state: &mut StoredState,
    rule_id: RuleId,
    rule: &Rule,
) -> Result<Change<Rule>, ServerError> {
    let existing = state
        .rules
        .get(&rule_id)
        .ok_or(ServerError::NotFound("the rule"))?;
    if rule.id != rule_id {
        return Err(ServerError::Invalid(
            "the rule id does not match the address".to_owned(),
        ));
    }

    let replaced = Rule {
        enabled: existing.enabled,
        added_at: existing.added_at,
        ..rule.clone()
    };
    state.rules.insert(rule_id, replaced.clone());
    let event_text = format!("Changed rule {}", replaced.title);
    Ok(Change::recorded(replaced, ChangeTopic::Rules, event_text))
}

fn remove_rule(
    state: &mut StoredState,
    rule_id: RuleId,
) -> Result<Change<()>, ServerError> {
    let removed = state
        .rules
        .remove(&rule_id)
        .ok_or(ServerError::NotFound("the rule"))?;
    let event_text = format!("Deleted rule {}", removed.title);
    Ok(Change::recorded((), ChangeTopic::Rules, event_text))
}
