use agon_shared::ids::ProjectId;
use reqwest::Method;

use crate::devices::{NodeError, SignedServerClient, fill_identifier_route};
use crate::projects::shared::{
    AddRepositoryRequest, PROJECT, PROJECT_REPOSITORIES, PROJECTS, Project,
    RemoveRepositoryRequest, SaveProjectRequest,
};

const PROJECT_PLACEHOLDER: &str = "project_id";

impl SignedServerClient<'_> {
    pub async fn list_projects(&self) -> Result<Vec<Project>, NodeError> {
        self.fetch(PROJECTS).await
    }

    pub async fn save_project(
        &self,
        request: &SaveProjectRequest,
    ) -> Result<(), NodeError> {
        self.submit(Method::POST, PROJECTS, request).await
    }

    pub async fn delete_project(
        &self,
        project_id: ProjectId,
    ) -> Result<(), NodeError> {
        let path =
            fill_identifier_route(PROJECT, PROJECT_PLACEHOLDER, project_id.0);
        self.submit_without_body(Method::DELETE, &path).await?;
        Ok(())
    }

    pub async fn add_repository(
        &self,
        project_id: ProjectId,
        request: &AddRepositoryRequest,
    ) -> Result<(), NodeError> {
        let path = fill_identifier_route(
            PROJECT_REPOSITORIES,
            PROJECT_PLACEHOLDER,
            project_id.0,
        );
        self.submit(Method::POST, &path, request).await
    }

    pub async fn remove_repository(
        &self,
        project_id: ProjectId,
        request: &RemoveRepositoryRequest,
    ) -> Result<Project, NodeError> {
        let path = fill_identifier_route(
            PROJECT_REPOSITORIES,
            PROJECT_PLACEHOLDER,
            project_id.0,
        );
        self.exchange(Method::DELETE, &path, request).await
    }
}
