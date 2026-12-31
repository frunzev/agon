use agon_shared::encryption::ItemProof;
use agon_shared::ids::SkillId;
use agon_shared::scope::workspace_scope_includes;

use super::skill_commands::find_stored_skill;
use crate::agents::features::edit_skills::{
    Skill, SkillImprovement, SkillInstructions,
};
use crate::devices::{
    Device, DeviceSession, NodeError, SignedServerClient, find_client_proof,
    find_member_proof,
};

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
pub fn has_confirmed_instructions(
    session: &DeviceSession,
    skill: &Skill,
    instructions: &SkillInstructions,
    devices: &[Device],
) -> bool {
    let named = &skill.scope.workspaces;
    let mut own_workspaces = session
        .keyring
        .workspace_ids()
        .filter(|own_id| workspace_scope_includes(named, *own_id));
    own_workspaces.all(|own_id| {
        let may_agents_sign = skill.improvement == SkillImprovement::Auto
            && find_client_proof(skill, devices, own_id).is_some();
        let signed_at = if may_agents_sign {
            find_member_proof(instructions, devices, own_id)
        } else {
            find_client_proof(instructions, devices, own_id)
        };
        signed_at.is_some()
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
    if !has_confirmed_instructions(session, &stored, &earlier, &devices) {
        return Ok(None);
    }
    let restored = SkillInstructions {
        proof: stored.instructions_proof,
        ..earlier
    };
    Ok(Some(session.prove(&restored)?))
}
