use std::collections::BTreeMap;

use agon_shared::encryption::SignedItem;
use agon_shared::ids::WorkspaceId;
use agon_shared::scope::WorkspaceScope;

use super::unconfirmed_item::UnconfirmedItem;
use crate::agents::{
    Rule, Skill, SkillInstructions, has_confirmed_instructions,
};
use crate::devices::{Device, DeviceSession, NodeError};
use crate::projects::Project;
use crate::tasks::shared::{Task, TaskPlace};
use crate::workflows::WorkflowDocument;
use crate::workspaces::{
    Workspace, WorkspaceApprovals, WorkspaceProtection, list_workspaces,
};

pub(super) struct SavedItems {
    workspaces: Vec<Workspace>,
    projects: Vec<Project>,
    rules: Vec<Rule>,
    skills: Vec<Skill>,
    tasks: Vec<Task>,
}

impl SavedItems {
    pub(super) async fn read(
        session: &DeviceSession,
    ) -> Result<Self, NodeError> {
        let client = session.client();
        Ok(Self {
            workspaces: list_workspaces(session).await?,
            projects: client.list_projects().await?,
            rules: client.list_rules().await?,
            skills: client.list_skills().await?,
            tasks: client.list_tasks().await?,
        })
    }

    pub(super) async fn list_unconfirmed(
        &self,
        session: &DeviceSession,
    ) -> Result<Vec<UnconfirmedItem>, NodeError> {
        let devices = &session.list_devices().await?;
        let mut unconfirmed = Vec::new();
        for workspace in &self.workspaces {
            let own = &only_in(workspace.id);
            let approvals = WorkspaceApprovals {
                workspace_id: workspace.id,
                approval_policy: workspace.approval_policy,
                proof: workspace.proofs.approval_policy.clone(),
            };
            if needs_confirming(session, devices, own, &approvals) {
                unconfirmed.push(UnconfirmedItem::Approvals(approvals));
            }
            let protection = WorkspaceProtection {
                workspace_id: workspace.id,
                protected_files: workspace.protected_files.clone(),
                proof: workspace.proofs.protected_files.clone(),
            };
            if needs_confirming(session, devices, own, &protection) {
                unconfirmed.push(UnconfirmedItem::Protection(protection));
            }
        }
        for project in &self.projects {
            let own = &only_in(project.workspace_id);
            if needs_confirming(session, devices, own, project) {
                unconfirmed.push(UnconfirmedItem::Project(project.clone()));
            }
        }
        for rule in &self.rules {
            let named = &rule.scope.workspaces;
            if needs_confirming(session, devices, named, rule) {
                unconfirmed.push(UnconfirmedItem::Rule(rule.clone()));
            }
        }
        for skill in &self.skills {
            if needs_skill_confirming(session, devices, skill) {
                let skill = Box::new(skill.clone());
                unconfirmed.push(UnconfirmedItem::Skill(skill));
            }
        }
        for task in &self.tasks {
            let Some(workspace_id) = self.find_place(task) else {
                continue;
            };
            let own = &only_in(workspace_id);
            if needs_confirming(session, devices, own, task) {
                let task = Box::new(task.clone());
                unconfirmed.push(UnconfirmedItem::Task(task));
            }
        }
        Ok(unconfirmed)
    }

    pub(super) async fn list_names(
        &self,
        session: &DeviceSession,
    ) -> Result<BTreeMap<String, String>, NodeError> {
        let devices = &session.list_devices().await?;
        let mut names = BTreeMap::new();
        for workspace in &self.workspaces {
            names.insert(workspace.id.0.to_string(), workspace.name.clone());
        }
        for project in &self.projects {
            let own = &only_in(project.workspace_id);
            let is_confirmed = session.trusts(project, own, devices);
            let name = session.keyring.open_names_within(&project.name);
            let shown_name = mark_unconfirmed(name, is_confirmed);
            names.insert(project.id.0.to_string(), shown_name);
        }
        for skill in &self.skills {
            let scope = &skill.scope.workspaces;
            let is_confirmed = session.trusts(skill, scope, devices);
            let shown_name =
                mark_unconfirmed(skill.name.clone(), is_confirmed);
            names.insert(skill.id.0.to_string(), shown_name);
        }
        for listing in session.client().list_workflows().await? {
            let workflow = listing.workflow;
            let document = WorkflowDocument::from(&workflow);
            let scope = &workflow.availability;
            let is_confirmed = session.trusts(&document, scope, devices);
            let shown_name = mark_unconfirmed(workflow.name, is_confirmed);
            names.insert(workflow.id.0.to_string(), shown_name);
        }
        for device in devices {
            names.insert(device.id.0.clone(), device.name.clone());
        }
        Ok(names)
    }

    fn find_place(&self, task: &Task) -> Option<WorkspaceId> {
        match task.place {
            TaskPlace::InWorkspace { workspace_id } => Some(workspace_id),
            TaskPlace::InProject { project_id } => self
                .projects
                .iter()
                .find(|project| project.id == project_id)
                .map(|project| project.workspace_id),
        }
    }
}

fn mark_unconfirmed(name: String, is_confirmed: bool) -> String {
    if is_confirmed {
        return name;
    }
    format!("{name} (not confirmed)")
}

fn only_in(workspace_id: WorkspaceId) -> WorkspaceScope {
    WorkspaceScope::OnlyWorkspaces {
        workspaces: std::iter::once(workspace_id).collect(),
    }
}

fn needs_confirming<Item: SignedItem>(
    session: &DeviceSession,
    devices: &[Device],
    scope: &WorkspaceScope,
    item: &Item,
) -> bool {
    session.reaches(scope) && !session.trusts(item, scope, devices)
}

fn needs_skill_confirming(
    session: &DeviceSession,
    devices: &[Device],
    skill: &Skill,
) -> bool {
    let instructions = SkillInstructions::from(skill);
    needs_confirming(session, devices, &skill.scope.workspaces, skill)
        || !has_confirmed_instructions(session, skill, &instructions, devices)
}
