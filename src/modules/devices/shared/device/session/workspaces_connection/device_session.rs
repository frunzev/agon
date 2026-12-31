use agon_shared::encryption::{DeviceIdentity, ItemProof, WorkspaceKey};
use agon_shared::ids::WorkspaceId;
use agon_shared::scope::Scope;
use reqwest::Method;

use super::account_conversions::describe_device;
use crate::agents::{
    Skill, SkillInstructions, has_confirmed_instructions, open_skill,
    share_skill,
};
use crate::devices::shared::{Device, DeviceSession, NodeError};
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
        Ok(self.trusted_devices.keep_proven(&own_id, listed)?)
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
        let devices = self.list_devices().await?;
        let mut shared_skills = Vec::new();
        for skill in self.client().list_skills().await? {
            if skill.scope == Scope::everywhere()
                && let Ok(opened) = open_skill(&self.keyring, &skill)
            {
                let shared = share_skill(workspace_key, &skill, &opened)?;
                shared_skills.push(Skill {
                    instructions_proof: self
                        .prove_shared(&skill, &shared, &devices)?,
                    ..shared
                });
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

impl DeviceSession {
    fn prove_shared(
        &self,
        stored: &Skill,
        shared: &Skill,
        devices: &[Device],
    ) -> Result<Option<ItemProof>, NodeError> {
        let earlier = SkillInstructions::from(stored);
        if !has_confirmed_instructions(self, stored, &earlier, devices) {
            return Ok(None);
        }
        let widened = SkillInstructions {
            proof: earlier.proof,
            ..SkillInstructions::from(shared)
        };
        Ok(Some(self.prove(&widened)?))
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
