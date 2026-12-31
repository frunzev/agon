use agon_shared::ids::{SkillId, WorkspaceId, generate_uuid};
use agon_shared::names::validate_name;
use agon_shared::scope::{Scope, workspace_scope_includes};
use serde::Deserialize;
use serde_json::Value;

use super::sealed_skill::{open_skill, seal_skill};
use super::skill_proofs::{prove_undo, sign_skill};
use crate::agents::features::edit_skills::{
    SaveSkillRequest, Skill, SkillImprovement, SkillSource, SkillUsage,
    UndoSkillChangeRequest,
};
use crate::agents::shared::log_left_out_item;
use crate::devices::{
    DeviceSession, Node, NodeError, SignedServerClient, encode_reply,
};
use crate::workflows::{remove_skill_from_workflows, seals_same_text};
use crate::workspaces::{
    UnreadableSealedText, WorkspaceKeyring, list_current_keys,
};

const SKILL_KIND: &str = "skill";

pub const SKILL_COMMAND_NAMES: [&str; 5] = [
    "list_skills",
    "create_skill",
    "update_skill",
    "delete_skill",
    "undo_skill_change",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum SkillCommand {
    ListSkills {
        workspace_id: WorkspaceId,
    },
    CreateSkill {
        workspace_id: WorkspaceId,
        name: String,
        summary: String,
        instructions: String,
        scope: Scope,
        usage: SkillUsage,
        improvement: SkillImprovement,
    },
    UpdateSkill {
        workspace_id: WorkspaceId,
        skill_id: SkillId,
        name: String,
        summary: String,
        instructions: String,
        scope: Scope,
        usage: SkillUsage,
        improvement: SkillImprovement,
    },
    DeleteSkill {
        skill_id: SkillId,
    },
    UndoSkillChange {
        skill_id: SkillId,
    },
}

pub async fn handle_skill_command(
    node: &Node,
    command: SkillCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        SkillCommand::ListSkills { workspace_id } => {
            session.keyring.key_for(workspace_id)?;
            let stored_skills = client.list_skills().await?;
            let usable_skills = list_usable_skills(
                &session.keyring,
                &stored_skills,
                workspace_id,
            );
            encode_reply(&usable_skills)
        }
        SkillCommand::CreateSkill {
            workspace_id,
            name,
            summary,
            instructions,
            scope,
            usage,
            improvement,
        } => {
            validate_name(&name)?;
            let skill = Skill {
                id: SkillId(generate_uuid()),
                name,
                summary,
                instructions,
                scope,
                usage,
                source: SkillSource::Created,
                improvement,
                history: Vec::new(),
                proof: None,
                instructions_proof: None,
            };
            let workspaces = &skill.scope.workspaces;
            let workspace_keys =
                session.keyring.keys_for_scope(workspace_id, workspaces)?;
            let sealed_skill = seal_skill(&workspace_keys, &skill)?;
            let request = SaveSkillRequest {
                skill: sign_skill(&session, sealed_skill)?,
            };
            client.save_skill(&request).await?;
            encode_reply(&skill)
        }
        SkillCommand::UpdateSkill {
            workspace_id,
            skill_id,
            name,
            summary,
            instructions,
            scope,
            usage,
            improvement,
        } => {
            let skill = Skill {
                id: skill_id,
                name,
                summary,
                instructions,
                scope,
                usage,
                source: SkillSource::Created,
                improvement,
                history: Vec::new(),
                proof: None,
                instructions_proof: None,
            };
            let stored =
                replace_skill(&session, &client, workspace_id, &skill).await?;
            encode_reply(&stored)
        }
        SkillCommand::DeleteSkill { skill_id } => {
            client.delete_skill(skill_id).await?;
            remove_skill_from_workflows(&session, &client, skill_id).await?;
            Ok(Value::Null)
        }
        SkillCommand::UndoSkillChange { skill_id } => {
            let request = UndoSkillChangeRequest {
                proof: prove_undo(&session, &client, skill_id).await?,
            };
            let restored =
                client.undo_skill_change(skill_id, &request).await?;
            encode_reply(&open_skill(&session.keyring, &restored)?)
        }
    }
}

async fn replace_skill(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    skill: &Skill,
) -> Result<Skill, NodeError> {
    validate_name(&skill.name)?;
    let workspaces = &skill.scope.workspaces;
    let chains = session.keyring.chains_for_scope(workspace_id, workspaces)?;
    let stored_skill = find_stored_skill(client, skill.id).await?;
    session.keyring.open_text(&stored_skill.instructions)?;
    let (scope, name) = (&stored_skill.scope.workspaces, &stored_skill.name);
    session
        .require_confirmed_in_scope(&stored_skill, scope, SKILL_KIND, name)
        .await?;
    let sealed_skill = seal_skill(&list_current_keys(&chains), skill)?;

    let is_unchanged = seals_same_text(
        &chains,
        &stored_skill.instructions,
        &skill.instructions,
    );
    let instructions = if is_unchanged {
        stored_skill.instructions
    } else {
        sealed_skill.instructions.clone()
    };
    let changed = Skill {
        instructions,
        proof: stored_skill.proof,
        instructions_proof: stored_skill.instructions_proof,
        ..sealed_skill
    };
    let request = SaveSkillRequest {
        skill: sign_skill(session, changed)?,
    };
    let stored = client.update_skill(skill.id, &request).await?;
    Ok(open_skill(&session.keyring, &stored)?)
}

pub(super) async fn find_stored_skill(
    client: &SignedServerClient<'_>,
    skill_id: SkillId,
) -> Result<Skill, NodeError> {
    let skills = client.list_skills().await?;
    let stored_skill = skills.into_iter().find(|skill| skill.id == skill_id);
    stored_skill.ok_or_else(|| NodeError::NotFound {
        kind: SKILL_KIND,
        identifier: skill_id.0.to_string(),
    })
}

fn list_usable_skills(
    keyring: &WorkspaceKeyring,
    stored_skills: &[Skill],
    workspace_id: WorkspaceId,
) -> Vec<Skill> {
    let scoped_skills = stored_skills.iter().filter(|skill| {
        workspace_scope_includes(&skill.scope.workspaces, workspace_id)
    });
    let mut usable_skills = Vec::new();
    for skill in scoped_skills {
        match open_skill(keyring, skill) {
            Ok(opened_skill) => usable_skills.push(opened_skill),
            Err(UnreadableSealedText) => {
                log_left_out_item("skill", skill.id.0);
            }
        }
    }
    usable_skills
}
