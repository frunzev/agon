use agon_shared::policies::ProtectedFiles;
use serde::{Deserialize, Serialize};

use super::project::{Project, Repository};
use super::requirement_reviews::RequirementReviewChoice;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetProtectedFilesRequest {
    pub protected_files: ProtectedFiles,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetRequirementReviewRequest {
    pub choice: RequirementReviewChoice,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaveProjectRequest {
    pub project: Project,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddRepositoryRequest {
    pub repository: Repository,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoveRepositoryRequest {
    pub address: String,
}
