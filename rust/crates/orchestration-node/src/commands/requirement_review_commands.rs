use orchestration_api::catalog::SetRequirementReviewRequest;
use orchestration_core::identifiers::ProjectId;
use orchestration_core::requirement_reviews::{
    RequirementReviewChoice, validate_requirement_review_choice,
};
use serde::Deserialize;
use serde_json::Value;

use crate::command_reply::encode_reply;
use crate::node::Node;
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
    let reviews = match command {
        RequirementReviewCommand::ListRequirementReviews { project_id } => {
            client.list_requirement_reviews(project_id).await?
        }
        RequirementReviewCommand::SetRequirementReview {
            project_id,
            choice,
        } => {
            validate_requirement_review_choice(&choice)?;
            let request = SetRequirementReviewRequest { choice };
            client.set_requirement_review(project_id, &request).await?
        }
    };
    encode_reply(&reviews)
}
