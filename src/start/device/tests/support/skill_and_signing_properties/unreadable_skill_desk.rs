use agon_modules::agents::Skill;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::approval_and_forget_properties::unreadable_approval_desk::{
    FIRST_INSTRUCTIONS, ListingCheck, UnreadableText, check_listings,
    create_improvable_skill, post_unreadable_proposal, seal_unreadably,
    unreadable_texts,
};
use crate::support::command_builders::create_skill_command;
use crate::support::property_failure::fail;
use crate::support::runner_access::ClaimedRun;
use crate::support::server_access::use_server_at;

pub const UNREADABLE_PROBLEM: &str =
    "the sealed text cannot be opened with any workspace key";
const AUTOMATIC_IMPROVEMENT: &str = "auto";

#[derive(Debug)]
pub struct CreatedSkill {
    pub id: String,
    pub name: String,
}

#[derive(Debug)]
pub struct UnreadableSkill {
    pub created: CreatedSkill,
    pub sealed: String,
}

pub fn create_automatic_skill(
    claimed: &ClaimedRun,
) -> Result<CreatedSkill, String> {
    let (id, name) = create_improvable_skill(
        claimed,
        FIRST_INSTRUCTIONS,
        AUTOMATIC_IMPROVEMENT,
    )?;
    Ok(CreatedSkill { id, name })
}

pub fn create_unreadable_skill(
    claimed: &ClaimedRun,
    unreadable: &UnreadableText,
) -> Result<UnreadableSkill, String> {
    let created = create_automatic_skill(claimed)?;
    let sealed = seal_unreadably(unreadable)?;
    post_unreadable_proposal(claimed, &created.id, &sealed)?;
    Ok(UnreadableSkill { created, sealed })
}

pub fn check_unreadable_skills<Check>(check: Check)
where
    Check: Fn(&ClaimedRun, &UnreadableSkill) -> ListingCheck,
{
    check_listings(&unreadable_texts(), |claimed, unreadable| {
        let broken =
            create_unreadable_skill(claimed, &unreadable).map_err(fail)?;
        check(claimed, &broken)
    });
}

pub fn list_skills(claimed: &ClaimedRun) -> Result<Vec<Value>, String> {
    let prepared = &claimed.prepared;
    let listed = prepared.device.run(&json!({
        "command": "list_skills",
        "workspace_id": prepared.workspace_id,
    }))?;
    Ok(listed.as_array().cloned().unwrap_or_default())
}

pub fn find_listed_skill(listed: &[Value], skill_id: &str) -> Option<Value> {
    let wanted = json!(skill_id);
    listed.iter().find(|skill| skill["id"] == wanted).cloned()
}

pub fn read_stored_skill(
    claimed: &ClaimedRun,
    skill_id: &str,
) -> Result<Option<Skill>, String> {
    let identity = claimed.prepared.device.load_identity()?;
    let stored =
        use_server_at(&claimed.prepared.server.address, async |server| {
            server.signed(&identity).list_skills().await
        })?;
    let wanted =
        Uuid::parse_str(skill_id).map_err(|problem| problem.to_string())?;
    Ok(stored.into_iter().find(|skill| skill.id.0 == wanted))
}

pub fn check_sealed_skill_is_kept(
    claimed: &ClaimedRun,
    broken: &UnreadableSkill,
) -> Result<Skill, TestCaseError> {
    let stored =
        read_stored_skill(claimed, &broken.created.id).map_err(fail)?;
    let stored = stored.ok_or_else(|| fail("the skill is kept"))?;
    prop_assert_eq!(&stored.instructions, &broken.sealed);
    Ok(stored)
}

pub fn update_skill(
    claimed: &ClaimedRun,
    skill: &CreatedSkill,
    instructions: &str,
) -> Result<Value, String> {
    let prepared = &claimed.prepared;
    let mut command =
        create_skill_command(&prepared.workspace_id, instructions);
    command["command"] = json!("update_skill");
    command["skill_id"] = json!(skill.id);
    command["name"] = json!(skill.name);
    command["improvement"] = json!(AUTOMATIC_IMPROVEMENT);
    prepared.device.run(&command)
}

pub fn undo_skill_change(
    claimed: &ClaimedRun,
    skill_id: &str,
) -> Result<Value, String> {
    claimed.prepared.device.run(&json!({
        "command": "undo_skill_change",
        "skill_id": skill_id,
    }))
}
