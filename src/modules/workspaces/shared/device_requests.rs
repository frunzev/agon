use agon_shared::ids::{DeviceId, WorkspaceId};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::device_neighbours::AccountServer;
use super::device_problem::DeviceProblem;

const WORKSPACE_PLACEHOLDER: &str = "{workspace_id}";
const DEVICE_PLACEHOLDER: &str = "{device_id}";
const ALLOWED_PUNCTUATION: char = '-';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestMethod {
    Get,
    Post,
    Put,
    Delete,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerRequest {
    pub method: RequestMethod,
    pub path: String,
    pub body: Vec<u8>,
}

impl ServerRequest {
    #[must_use]
    pub fn without_body(method: RequestMethod, path: &str) -> Self {
        Self {
            method,
            path: path.to_owned(),
            body: Vec::new(),
        }
    }

    pub fn with_body<Body: Serialize>(
        method: RequestMethod,
        path: &str,
        body: &Body,
    ) -> Result<Self, DeviceProblem> {
        Ok(Self {
            method,
            path: path.to_owned(),
            body: serde_json::to_vec(body)?,
        })
    }
}

pub async fn ask_for<Answer: DeserializeOwned>(
    server: &impl AccountServer,
    request: ServerRequest,
) -> Result<Answer, DeviceProblem> {
    let answer = server.ask(request).await?;
    serde_json::from_slice(&answer).map_err(DeviceProblem::UnreadableAnswer)
}

#[must_use]
pub fn name_workspace_path(
    template: &str,
    workspace_id: WorkspaceId,
) -> String {
    template.replace(WORKSPACE_PLACEHOLDER, &workspace_id.0.to_string())
}

pub fn name_member_path(
    template: &str,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> Result<String, DeviceProblem> {
    let device_text = &device_id.0;
    let is_path_segment = !device_text.is_empty()
        && device_text.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || character == ALLOWED_PUNCTUATION
        });
    if !is_path_segment {
        return Err(DeviceProblem::InvalidRouteValue(device_text.clone()));
    }
    let workspace_path = name_workspace_path(template, workspace_id);
    Ok(workspace_path.replace(DEVICE_PLACEHOLDER, device_text))
}
