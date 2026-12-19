use orchestration_api::catalog::SetRequirementReviewRequest;
use orchestration_api::routes::PROJECT_REQUIREMENT_REVIEWS;
use orchestration_core::identifiers::ProjectId;
use orchestration_core::requirement_reviews::RequirementReview;
use reqwest::Method;

use super::route_paths::fill_route;
use super::signed_server_client::SignedServerClient;
use crate::node_error::NodeError;

const PROJECT_PLACEHOLDER: &str = "project_id";

impl SignedServerClient<'_> {
    pub async fn list_requirement_reviews(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<RequirementReview>, NodeError> {
        let path = requirement_reviews_path(project_id)?;
        self.fetch(&path).await
    }

    pub async fn set_requirement_review(
        &self,
        project_id: ProjectId,
        request: &SetRequirementReviewRequest,
    ) -> Result<Vec<RequirementReview>, NodeError> {
        let path = requirement_reviews_path(project_id)?;
        self.exchange(Method::PUT, &path, request).await
    }
}

fn requirement_reviews_path(
    project_id: ProjectId,
) -> Result<String, NodeError> {
    let project_text = project_id.0.to_string();
    fill_route(
        PROJECT_REQUIREMENT_REVIEWS,
        &[(PROJECT_PLACEHOLDER, &project_text)],
    )
}
