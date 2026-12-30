use agon_shared::ids::ProjectId;
use serde::Deserialize;
use serde_json::Value;

use crate::devices::{DeviceSession, Node, NodeError, encode_reply};
use crate::projects::shared::{
    RequirementReview, RequirementReviewChoice, SetRequirementReviewRequest,
    find_project, open_review, seal_review_choice,
    validate_requirement_review_choice,
};

pub const REQUIREMENT_REVIEW_COMMAND_NAMES: [&str; 2] =
    ["list_requirement_reviews", "set_requirement_review"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum RequirementReviewCommand {
    ListRequirementReviews {
        project_id: ProjectId,
    },
    SetRequirementReview {
        project_id: ProjectId,
        choice: RequirementReviewChoice,
    },
}

pub async fn handle_requirement_review_command(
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
