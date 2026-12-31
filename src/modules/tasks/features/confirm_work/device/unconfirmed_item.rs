use agon_shared::encryption::{SignedItem, fingerprint_shown_content};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::ApprovalPolicy;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::agents::{
    Rule, SaveRuleRequest, SaveSkillRequest, Skill, SkillInstructions,
    open_rule, open_skill, sign_skill,
};
use crate::devices::{DeviceSession, NodeError};
use crate::projects::{
    Project, SaveProjectRequest, SetProtectedFilesRequest, open_project,
};
use crate::tasks::shared::{
    ChangeWorkspaceApprovalPolicyRequest, Task, TaskStatus, UpdateTaskRequest,
    open_task,
};
use crate::workspaces::{
    WorkspaceApprovals, WorkspaceKeyring, WorkspaceProtection,
};

const UNSIGNED_FIELDS: [&str; 9] = [
    "id",
    "status",
    "created_at",
    "saved_by",
    "added_at",
    "source",
    "history",
    "proof",
    "instructions_proof",
];
const INSTRUCTIONS_FIELD: &str = "instructions";
const ASKS_FIRST_FIELD: &str = "agents_ask_first";
const APPROVALS_NAME: &str = "Commands and pushes";
const PROTECTION_NAME: &str = "Files agents can't read";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    WorkspaceApprovals,
    WorkspaceProtection,
    Project,
    Rule,
    Skill,
    Task,
}

#[derive(Debug)]
pub(super) enum UnconfirmedItem {
    Approvals(WorkspaceApprovals),
    Protection(WorkspaceProtection),
    Project(Project),
    Rule(Rule),
    Skill(Box<Skill>),
    Task(Box<Task>),
}

#[derive(Debug)]
pub(super) struct OpenedItem {
    pub(super) name: String,
    pub(super) content: Value,
}

impl UnconfirmedItem {
    pub(super) fn kind(&self) -> ItemKind {
        match self {
            Self::Approvals(_) => ItemKind::WorkspaceApprovals,
            Self::Protection(_) => ItemKind::WorkspaceProtection,
            Self::Project(_) => ItemKind::Project,
            Self::Rule(_) => ItemKind::Rule,
            Self::Skill(_) => ItemKind::Skill,
            Self::Task(_) => ItemKind::Task,
        }
    }

    pub(super) fn is_finished(&self) -> bool {
        matches!(self, Self::Task(task) if task.status == TaskStatus::Done)
    }

    pub(super) fn id(&self) -> Uuid {
        match self {
            Self::Approvals(approvals) => approvals.id(),
            Self::Protection(protection) => protection.id(),
            Self::Project(project) => SignedItem::id(project),
            Self::Rule(rule) => SignedItem::id(rule),
            Self::Skill(skill) => SignedItem::id(skill.as_ref()),
            Self::Task(task) => SignedItem::id(task.as_ref()),
        }
    }

    pub(super) fn fingerprint(&self) -> Result<String, NodeError> {
        let parts = match self {
            Self::Approvals(approvals) => encode_parts(approvals)?,
            Self::Protection(protection) => encode_parts(protection)?,
            Self::Project(project) => encode_parts(project)?,
            Self::Rule(rule) => encode_parts(rule)?,
            Self::Skill(skill) => {
                let instructions = SkillInstructions::from(skill.as_ref());
                let mut parts = encode_parts(skill.as_ref())?;
                parts.extend(encode_parts(&instructions)?);
                parts
            }
            Self::Task(task) => encode_parts(task.as_ref())?,
        };
        let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
        Ok(fingerprint_shown_content(&parts))
    }

    pub(super) fn open(
        &self,
        keyring: &WorkspaceKeyring,
    ) -> Result<OpenedItem, NodeError> {
        match self {
            Self::Approvals(approvals) => {
                let asks_first = approvals.approval_policy
                    == ApprovalPolicy::AskBeforeRiskyActions;
                Ok(OpenedItem {
                    name: APPROVALS_NAME.to_owned(),
                    content: json!({ ASKS_FIRST_FIELD: asks_first }),
                })
            }
            Self::Protection(protection) => {
                show_item(PROTECTION_NAME.to_owned(), protection)
            }
            Self::Project(project) => {
                let opened = open_project(keyring, project)?;
                show_item(opened.name.clone(), &opened)
            }
            Self::Rule(rule) => {
                let opened = open_rule(keyring, rule)?;
                show_item(opened.title.clone(), &opened)
            }
            Self::Skill(skill) => {
                let opened = open_skill(keyring, skill)?;
                let mut shown = show_item(opened.name.clone(), &opened)?;
                shown.content[INSTRUCTIONS_FIELD] =
                    Value::String(opened.instructions);
                Ok(shown)
            }
            Self::Task(task) => {
                let opened = open_task(keyring, task)?;
                show_item(opened.title.clone(), &opened)
            }
        }
    }

    pub(super) async fn confirm(
        &self,
        session: &DeviceSession,
    ) -> Result<(), NodeError> {
        let client = session.client();
        match self {
            Self::Approvals(approvals) => {
                let request = ChangeWorkspaceApprovalPolicyRequest {
                    approval_policy: approvals.approval_policy,
                    proof: Some(session.prove(approvals)?),
                };
                let workspace_id = approvals.workspace_id;
                client
                    .change_workspace_approval_policy(workspace_id, &request)
                    .await?;
            }
            Self::Protection(protection) => {
                let request = SetProtectedFilesRequest {
                    protected_files: protection.protected_files.clone(),
                    proof: Some(session.prove(protection)?),
                };
                let workspace_id: WorkspaceId = protection.workspace_id;
                client.set_protected_files(workspace_id, &request).await?;
            }
            Self::Project(project) => {
                let project = Project {
                    proof: Some(session.prove(project)?),
                    ..project.clone()
                };
                client.save_project(&SaveProjectRequest { project }).await?;
            }
            Self::Rule(rule) => {
                let request = SaveRuleRequest {
                    rule: Rule {
                        proof: Some(session.prove(rule)?),
                        ..rule.clone()
                    },
                };
                client.update_rule(rule.id, &request).await?;
            }
            Self::Skill(skill) => {
                let request = SaveSkillRequest {
                    skill: sign_skill(session, skill.as_ref().clone())?,
                };
                client.update_skill(skill.id, &request).await?;
            }
            Self::Task(task) => {
                let request = UpdateTaskRequest {
                    task: Task {
                        proof: Some(session.prove(task.as_ref())?),
                        ..task.as_ref().clone()
                    },
                };
                client.update_task(task.id, &request).await?;
            }
        }
        Ok(())
    }
}

fn encode_parts<Item: SignedItem>(
    item: &Item,
) -> Result<Vec<Vec<u8>>, NodeError> {
    Ok(vec![
        Item::DOMAIN.as_bytes().to_vec(),
        item.id().as_bytes().to_vec(),
        serde_json::to_vec(&item.statement())?,
    ])
}

fn show_item<Item: SignedItem>(
    name: String,
    opened: &Item,
) -> Result<OpenedItem, NodeError> {
    let mut content = serde_json::to_value(opened.statement())?;
    if let Value::Object(fields) = &mut content {
        fields.retain(|field, _| !UNSIGNED_FIELDS.contains(&field.as_str()));
    }
    Ok(OpenedItem { name, content })
}
