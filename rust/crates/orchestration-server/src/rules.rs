use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use orchestration_api::catalog::{SaveRuleRequest, SetRuleEnabledRequest};
use orchestration_api::updates::ChangeTopic;
use orchestration_core::identifiers::RuleId;
use orchestration_core::library::Rule;
use orchestration_core::rule_titles::validate_rule_title;
use uuid::Uuid;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::library_access::{
    reaches_scope, require_rule_change, require_scope_deletion,
    require_whole_scope_access,
};
use crate::server::SharedServer;
use crate::stored_state::StoredState;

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
        let rule_id = save_request.rule.id;
        if state.rules.contains_key(&rule_id) {
            require_rule_change(state, caller_id, rule_id)?;
        }
        let new_scope = &save_request.rule.scope;
        require_whole_scope_access(state, caller_id, new_scope)?;
        Ok(store_rule(state, &save_request.rule))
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
        switch_rule(state, rule_id, toggle.enabled)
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
        require_rule_change(state, caller_id, rule_id)?;
        let new_scope = &save_request.rule.scope;
        require_whole_scope_access(state, caller_id, new_scope)?;
        replace_rule(state, rule_id, &save_request.rule)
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
        if let Some(rule) = state.rules.get(&rule_id) {
            require_scope_deletion(state, caller_id, &rule.scope)?;
        }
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
    enabled: bool,
) -> Result<Change<Rule>, ServerError> {
    let rule = state
        .rules
        .get_mut(&rule_id)
        .ok_or(ServerError::NotFound("the rule"))?;
    rule.enabled = enabled;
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
