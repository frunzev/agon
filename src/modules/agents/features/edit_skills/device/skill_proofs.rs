use agon_shared::encryption::ItemProof;
use agon_shared::ids::{SkillId, WorkspaceId};
use agon_shared::scope::workspace_scope_includes;
use chrono::{DateTime, Utc};

use super::skill_commands::find_stored_skill;
use crate::agents::features::edit_skills::{
    AgentInstructions, Skill, SkillImprovement, SkillInstructions,
};
use crate::devices::{
    Device, DeviceSession, NodeError, SignedServerClient, find_client_proof,
    find_member_proof,
};

pub const INSTRUCTIONS_KIND: &str = "instructions of the skill";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InstructionsAuthor {
    Person,
    Agent,
}

pub fn sign_skill(
    session: &DeviceSession,
    sealed: Skill,
) -> Result<Skill, NodeError> {
    let instructions = SkillInstructions::from(&sealed);
    Ok(Skill {
        proof: Some(session.prove(&sealed)?),
        instructions_proof: Some(session.prove(&instructions)?),
        ..sealed
    })
}

#[must_use]
pub fn find_instructions_proof(
    skill: &Skill,
    instructions: &SkillInstructions,
    devices: &[Device],
    workspace_id: WorkspaceId,
) -> Option<DateTime<Utc>> {
    find_signature(skill, instructions, devices, workspace_id)
        .map(|(_author, signed_at)| signed_at)
}

fn find_signature(
    skill: &Skill,
    instructions: &SkillInstructions,
    devices: &[Device],
    workspace_id: WorkspaceId,
) -> Option<(InstructionsAuthor, DateTime<Utc>)> {
    let by_person = find_client_proof(instructions, devices, workspace_id);
    if let Some(signed_at) = by_person {
        return Some((InstructionsAuthor::Person, signed_at));
    }
    let may_agents_sign = skill.improvement == SkillImprovement::Auto
        && find_client_proof(skill, devices, workspace_id).is_some();
    if !may_agents_sign {
        return None;
    }
    let of_agent = AgentInstructions(instructions);
    find_member_proof(&of_agent, devices, workspace_id)
        .map(|signed_at| (InstructionsAuthor::Agent, signed_at))
}

#[must_use]
pub fn has_confirmed_instructions(
    session: &DeviceSession,
    skill: &Skill,
    instructions: &SkillInstructions,
    devices: &[Device],
) -> bool {
    find_author(session, skill, instructions, devices).is_some()
}

pub fn prove_again(
    session: &DeviceSession,
    skill: &Skill,
    confirmed: &SkillInstructions,
    replacing: &SkillInstructions,
    devices: &[Device],
) -> Result<Option<ItemProof>, NodeError> {
    let proof = match find_author(session, skill, confirmed, devices) {
        Some(InstructionsAuthor::Person) => session.prove(replacing)?,
        Some(InstructionsAuthor::Agent) => {
            session.prove(&AgentInstructions(replacing))?
        }
        None => return Ok(None),
    };
    Ok(Some(proof))
}

fn find_author(
    session: &DeviceSession,
    skill: &Skill,
    instructions: &SkillInstructions,
    devices: &[Device],
) -> Option<InstructionsAuthor> {
    let named = &skill.scope.workspaces;
    let own_workspaces = session
        .keyring
        .workspace_ids()
        .filter(|own_id| workspace_scope_includes(named, *own_id));
    let mut author = InstructionsAuthor::Person;
    for own_id in own_workspaces {
        let (found, _signed_at) =
            find_signature(skill, instructions, devices, own_id)?;
        if found == InstructionsAuthor::Agent {
            author = found;
        }
    }
    Some(author)
}

pub(super) async fn sign_edited_skill(
    session: &DeviceSession,
    stored: &Skill,
    edited: Skill,
) -> Result<Skill, NodeError> {
    let earlier = SkillInstructions::from(stored);
    let changed = SkillInstructions {
        proof: earlier.proof.clone(),
        ..SkillInstructions::from(&edited)
    };
    let keyring = &session.keyring;
    let has_same_words = keyring.open_text(&earlier.text)?
        == keyring.open_text(&changed.text)?;
    let instructions_proof = if has_same_words {
        let devices = session.list_devices().await?;
        prove_again(session, stored, &earlier, &changed, &devices)?
            .ok_or_else(|| {
                session.refuse_unconfirmed(INSTRUCTIONS_KIND, &stored.name)
            })?
    } else {
        session.prove(&changed)?
    };
    let replacing = Skill {
        proof: stored.proof.clone(),
        ..edited
    };
    Ok(Skill {
        proof: Some(session.prove(&replacing)?),
        instructions_proof: Some(instructions_proof),
        ..replacing
    })
}

pub(super) async fn prove_undo(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    skill_id: SkillId,
) -> Result<Option<ItemProof>, NodeError> {
    let stored = find_stored_skill(client, skill_id).await?;
    let Some(latest_change) = stored.history.last() else {
        return Ok(None);
    };
    let earlier = SkillInstructions {
        skill_id,
        text: latest_change.replaced_instructions.clone(),
        proof: latest_change.replaced_proof.clone(),
    };
    let devices = session.list_devices().await?;
    let restored = SkillInstructions {
        proof: stored.instructions_proof.clone(),
        ..earlier.clone()
    };
    prove_again(session, &stored, &earlier, &restored, &devices)
}
