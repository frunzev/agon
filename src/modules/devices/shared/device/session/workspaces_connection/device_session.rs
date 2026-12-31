use agon_shared::encryption::{DeviceIdentity, WorkspaceKey};
use agon_shared::ids::WorkspaceId;
use agon_shared::scope::Scope;
use reqwest::Method;

use super::account_conversions::describe_device;
use crate::agents::{Skill, open_skill, share_skill};
use crate::devices::shared::{Device, DeviceSession, ignore_own_removal};
use crate::workspaces::{
    AccountDevices, AccountServer, DeviceProblem, OwnKeys, ProjectPlaces,
    RequestMethod, ServerRequest, SharedSkills, WorkspaceDevice,
    WorkspaceKeyring,
};

impl AccountServer for DeviceSession {
    async fn ask(
        &self,
        request: ServerRequest,
    ) -> Result<Vec<u8>, DeviceProblem> {
        let method = name_method(request.method);
        let client = self.client();
        Ok(client
            .send_json(method, &request.path, request.body)
            .await?)
    }
}

impl AccountDevices for DeviceSession {
    type Device = Device;

    async fn list_devices(&self) -> Result<Vec<Device>, DeviceProblem> {
        Ok(self.client().list_unproven_devices().await?)
    }

    fn keep_proven(
        &self,
        listed: Vec<Device>,
    ) -> Result<Vec<Device>, DeviceProblem> {
        let own_id = self.identity.device_id();
        let listed = ignore_own_removal(&own_id, listed);
        Ok(self.trusted_devices.keep_proven(listed)?)
    }

    fn describe(&self, device: &Device) -> WorkspaceDevice {
        describe_device(device)
    }
}

impl OwnKeys for DeviceSession {
    fn identity(&self) -> &DeviceIdentity {
        &self.identity
    }

    fn keyring(&self) -> &WorkspaceKeyring {
        &self.keyring
    }
}

impl SharedSkills for DeviceSession {
    type Skills = Vec<Skill>;

    async fn share_skills_with(
        &self,
        workspace_key: &WorkspaceKey,
    ) -> Result<Vec<Skill>, DeviceProblem> {
        let mut shared_skills = Vec::new();
        for skill in self.client().list_skills().await? {
            if skill.scope == Scope::everywhere()
                && let Ok(opened) = open_skill(&self.keyring, &skill)
            {
                shared_skills.push(share_skill(
                    workspace_key,
                    &skill,
                    &opened,
                )?);
            }
        }
        Ok(shared_skills)
    }
}

impl ProjectPlaces for DeviceSession {
    async fn list_project_workspaces(
        &self,
    ) -> Result<Vec<WorkspaceId>, DeviceProblem> {
        let projects = self.client().list_projects().await?;
        Ok(projects
            .iter()
            .map(|project| project.workspace_id)
            .collect())
    }
}

fn name_method(method: RequestMethod) -> Method {
    match method {
        RequestMethod::Get => Method::GET,
        RequestMethod::Post => Method::POST,
        RequestMethod::Put => Method::PUT,
        RequestMethod::Delete => Method::DELETE,
    }
}
