use axum::Json;
use axum::extract::State;
use chrono::{DateTime, Utc};
use orchestration_api::catalog::SetRequirementReviewRequest;
use orchestration_api::updates::ChangeTopic;
use orchestration_core::identifiers::{DeviceId, ProjectId};
use orchestration_core::requirement_reviews::{
    RequirementReview, RequirementReviewChoice,
    apply_requirement_review_choice, validate_requirement_review_choice,
};
use uuid::Uuid;

use crate::authentication::SignedRequest;
use crate::change::Change;
use crate::error::ServerError;
use crate::extractors::{PathValue, parse_json_body};
use crate::memberships::require_workspace_member;
use crate::sealed_names::{takes_sealed_address, takes_sealed_name};
use crate::server::SharedServer;
use crate::stored_state::StoredState;

pub async fn list_requirement_reviews(
    State(server): State<SharedServer>,
    PathValue(project_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Vec<RequirementReview>>, ServerError> {
    request.caller.require_client()?;
    let project_id = ProjectId(project_uuid);
    let caller_id = &request.caller.device_id;
    let reviews = server.read(|state| {
        require_project_member(state, caller_id, project_id)?;
        Ok(find_requirement_reviews(state, project_id))
    })?;
    Ok(Json(reviews))
}

pub async fn set_requirement_review(
    State(server): State<SharedServer>,
    PathValue(project_uuid): PathValue<Uuid>,
    request: SignedRequest,
) -> Result<Json<Vec<RequirementReview>>, ServerError> {
    request.caller.require_client()?;
    let set_request: SetRequirementReviewRequest =
        parse_json_body(&request.body)?;
    check_choice(&set_request.choice)?;
    let project_id = ProjectId(project_uuid);
    let caller_id = &request.caller.device_id;
    let reviews = server.apply(caller_id, |state, now| {
        store_requirement_review(
            state,
            caller_id,
            project_id,
            &set_request.choice,
            now,
        )
    })?;
    Ok(Json(reviews))
}

fn check_choice(choice: &RequirementReviewChoice) -> Result<(), ServerError> {
    let is_sealed = takes_sealed_address(&choice.repository_address)
        && takes_sealed_name(&choice.feature)
        && takes_sealed_name(&choice.scenario);
    if is_sealed {
        return Ok(());
    }
    Ok(validate_requirement_review_choice(choice)?)
}

fn require_project_member(
    state: &StoredState,
    caller_id: &DeviceId,
    project_id: ProjectId,
) -> Result<(), ServerError> {
    let project = state
        .projects
        .get(&project_id)
        .ok_or(ServerError::NotFound("the project"))?;
    require_workspace_member(state, caller_id, project.workspace_id)
}

fn find_requirement_reviews(
    state: &StoredState,
    project_id: ProjectId,
) -> Vec<RequirementReview> {
    state
        .requirement_reviews
        .get(&project_id)
        .cloned()
        .unwrap_or_default()
}

fn store_requirement_review(
    state: &mut StoredState,
    caller_id: &DeviceId,
    project_id: ProjectId,
    choice: &RequirementReviewChoice,
    now: DateTime<Utc>,
) -> Result<Change<Vec<RequirementReview>>, ServerError> {
    require_project_member(state, caller_id, project_id)?;
    let reviews = state.requirement_reviews.entry(project_id).or_default();
    apply_requirement_review_choice(reviews, choice, caller_id, now);
    let stored_reviews = reviews.clone();
    if stored_reviews.is_empty() {
        state.requirement_reviews.remove(&project_id);
    }

    let approval_word = if choice.approved {
        "approved"
    } else {
        "not approved"
    };
    let event_text = format!(
        "Reviewed the requirement {} in {} of {}: {approval_word}",
        choice.scenario, choice.feature, choice.repository_address
    );
    Ok(Change::recorded(
        stored_reviews,
        ChangeTopic::Projects,
        event_text,
    ))
}
