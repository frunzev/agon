use agon_shared::ids::ProjectId;
use reqwest::Method;

use crate::devices::{NodeError, SignedServerClient, fill_identifier_route};
use crate::projects::shared::{
    PROJECT_REQUIREMENT_REVIEWS, RequirementReview,
    SetRequirementReviewRequest,
};

const PROJECT_PLACEHOLDER: &str = "project_id";

impl SignedServerClient<'_> {
    pub async fn list_requirement_reviews(
        &self,
        project_id: ProjectId,
    ) -> Result<Vec<RequirementReview>, NodeError> {
        let path = requirement_reviews_path(project_id);
        self.fetch(&path).await
    }

    pub async fn set_requirement_review(
        &self,
        project_id: ProjectId,
        request: &SetRequirementReviewRequest,
    ) -> Result<Vec<RequirementReview>, NodeError> {
        let path = requirement_reviews_path(project_id);
        self.exchange(Method::PUT, &path, request).await
    }
}

fn requirement_reviews_path(project_id: ProjectId) -> String {
    fill_identifier_route(
        PROJECT_REQUIREMENT_REVIEWS,
        PROJECT_PLACEHOLDER,
        project_id.0,
    )
}
