use orchestration_api::catalog::SetRequirementReviewRequest;
use orchestration_core::identifiers::ProjectId;
use orchestration_core::requirement_reviews::{
    RequirementReview, RequirementReviewChoice,
    validate_requirement_review_choice,
};
use serde::Deserialize;
use serde_json::Value;

use super::project_commands::find_project;
use crate::command_reply::encode_reply;
use crate::content_sealing::{open_review, seal_review_choice};
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;

pub(super) const REQUIREMENT_REVIEW_COMMAND_NAMES: [&str; 2] =
    ["list_requirement_reviews", "set_requirement_review"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum RequirementReviewCommand {
    ListRequirementReviews {
        project_id: ProjectId,
    },
    SetRequirementReview {
        project_id: ProjectId,
        choice: RequirementReviewChoice,
    },
}

pub(super) async fn handle_requirement_review_command(
    node: &Node,
    command: RequirementReviewCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    let stored_reviews = match command {
        RequirementReviewCommand::ListRequirementReviews { project_id } => {
            client.list_requirement_reviews(project_id).await?
        }
        RequirementReviewCommand::SetRequirementReview {
            project_id,
            choice,
        } => {
            validate_requirement_review_choice(&choice)?;
            let choice = name_as_stored(&session, project_id, choice).await?;
            let request = SetRequirementReviewRequest { choice };
            client.set_requirement_review(project_id, &request).await?
        }
    };

    let mut reviews = Vec::new();
    for review in &stored_reviews {
        reviews.push(open_review(&session.keyring, review)?);
    }
    encode_reply(&reviews)
}

async fn name_as_stored(
    session: &DeviceSession,
    project_id: ProjectId,
    choice: RequirementReviewChoice,
) -> Result<RequirementReviewChoice, NodeError> {
    let client = session.client();
    let stored_reviews = client.list_requirement_reviews(project_id).await?;
    let earlier = stored_reviews.into_iter().find(|review| {
        open_review(&session.keyring, review)
            .is_ok_and(|opened| is_same_requirement(&opened, &choice))
    });
    if let Some(earlier) = earlier {
        return Ok(RequirementReviewChoice {
            repository_address: earlier.repository_address,
            feature: earlier.feature,
            scenario: earlier.scenario,
            ..choice
        });
    }

    let projects = client.list_projects().await?;
    let project = find_project(&projects, project_id)?;
    let workspace_key = session.keyring.key_for(project.workspace_id)?;
    seal_review_choice(workspace_key, &choice)
}

fn is_same_requirement(
    review: &RequirementReview,
    choice: &RequirementReviewChoice,
) -> bool {
    review.repository_address == choice.repository_address
        && review.feature == choice.feature
        && review.scenario == choice.scenario
}
