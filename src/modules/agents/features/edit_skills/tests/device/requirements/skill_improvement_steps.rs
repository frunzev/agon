use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::edit_skills::device::requirements::skills_steps::NEVER_IMPROVED;
use crate::edit_skills::device::requirements::skills_world::SkillsWorld;
use crate::support::requirements::agon_edits::plan_edit;
use crate::support::requirements::agon_items::SKILL_KIND;
use crate::support::requirements::approvals_world::{
    APPROVED, list_approval_views,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::shown_approvals::decide_as_shown;

const IMPROVED_AT_ONCE: &str = "auto";
const IMPROVED_AFTER_ASKING: &str = "ask_me";
const INVISIBLE_CHARACTER: char = '\u{202e}';
const INVISIBLE_INSTRUCTIONS: &str = "Build the app\u{202e} and upload it.";
const SHOWN_CODE: &str = r"Build the app\\u{202e} and";
const DENIED: &str = "denied";

fn allow_improving(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.create_skill(&captured(captures, 0)?, IMPROVED_AT_ONCE, None)
}

fn allow_improving_after_asking(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.create_skill(&captured(captures, 0)?, IMPROVED_AFTER_ASKING, None)
}

fn forbid_improving(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.create_skill(&captured(captures, 0)?, NEVER_IMPROVED, None)
}

fn propose_instructions(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.propose_new_instructions(&captured(captures, 0)?)
}

fn propose_an_invisible_character(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.propose(&captured(captures, 0)?, INVISIBLE_INSTRUCTIONS)
}

fn check_invisible_character_shown(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let approval_id = world.wait_for_waiting_change()?;
    for view in list_approval_views(world.fleet()?)? {
        if view["approval"]["id"] != approval_id {
            continue;
        }
        let changes = view["skill_change"]["changes"].to_string();
        let is_raw = view.to_string().contains(INVISIBLE_CHARACTER);
        if changes.contains(SHOWN_CODE) && !is_raw {
            return Ok(());
        }
        return Err(format!("the user sees {view}"));
    }
    Err("the user sees no change".to_owned())
}

fn propose_to_ask_first_skill(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    allow_improving_after_asking(world, captures, table)?;
    propose_instructions(world, captures, table)
}

fn check_new_instructions_saved(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_new_instructions(&captured(captures, 0)?)
}

fn check_change_waits(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_waiting_change()?;
    Ok(())
}

fn decide_change(
    world: &mut SkillsWorld,
    decision: &str,
) -> Result<(), String> {
    let approval_id = world.wait_for_waiting_change()?;
    let fleet = world.fleet()?;
    decide_as_shown(|command| fleet.run(command), &approval_id, decision)?;
    Ok(())
}

fn check_saved_only_once_approved(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    world.check_old_instructions(&name)?;
    decide_change(world, APPROVED)?;
    world.wait_for_new_instructions(&name)
}

fn deny_change(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    decide_change(world, DENIED)
}

fn revoke_proposing_runner(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_for_waiting_change()?;
    world.revoke_runner()
}

fn check_change_waits_no_longer(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.find_waiting_change()? {
        Some(_) => Err("the change still waits for approval".to_owned()),
        None => Ok(()),
    }
}

fn check_old_instructions_kept(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_old_instructions(&captured(captures, 0)?)
}

fn check_proposal_refused(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let waiting_change = world.find_waiting_change()?;
    if waiting_change.is_some() {
        return Err("the proposal waits for approval".to_owned());
    }
    let name = world.last_skill()?;
    let skill = world.find_skill(&name)?;
    if skill["history"] != json!([]) {
        return Err(format!("the skill was changed: {skill}"));
    }
    Ok(())
}

fn ask_first_through_agon(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    let name = world.last_skill()?;
    let skill = world.find_skill(&name)?;
    let fleet = world.agents.fleet()?;
    let mut update = plan_edit(fleet, SKILL_KIND, &skill)?.command;
    update["instructions"] = skill["instructions"].clone();
    update["improvement"] = json!(IMPROVED_AFTER_ASKING);
    world
        .talk
        .answer_with_commands(fleet, &message, &[update])?;
    Ok(())
}

fn check_improved_only_after_asking(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let skill = world.find_skill(&captured(captures, 0)?)?;
    if skill["improvement"] != IMPROVED_AFTER_ASKING {
        return Err(format!("the skill is saved as {skill}"));
    }
    Ok(())
}

pub const SKILL_IMPROVEMENT_STEPS: &[StepDefinition<SkillsWorld>] = &[
    StepDefinition {
        pattern: "the skill {string} may be improved without asking",
        handler: allow_improving,
    },
    StepDefinition {
        pattern: "the skill {string} may be improved after asking",
        handler: allow_improving_after_asking,
    },
    StepDefinition {
        pattern: "the skill {string} may never be improved",
        handler: forbid_improving,
    },
    StepDefinition {
        pattern: "an agent proposes new instructions for {string}",
        handler: propose_instructions,
    },
    StepDefinition {
        pattern: "an agent proposes an instruction with an invisible \
                  character for {string}",
        handler: propose_an_invisible_character,
    },
    StepDefinition {
        pattern: "the user sees the code of this character in the proposed \
                  change",
        handler: check_invisible_character_shown,
    },
    StepDefinition {
        pattern: "an agent proposed new instructions for {string}",
        handler: propose_to_ask_first_skill,
    },
    StepDefinition {
        pattern: "{string} is saved with the new instructions",
        handler: check_new_instructions_saved,
    },
    StepDefinition {
        pattern: "the user is asked to approve the change",
        handler: check_change_waits,
    },
    StepDefinition {
        pattern: "the change waits for approval",
        handler: check_change_waits,
    },
    StepDefinition {
        pattern: "{string} keeps its old instructions until approved",
        handler: check_saved_only_once_approved,
    },
    StepDefinition {
        pattern: "the user revokes the runner of that agent",
        handler: revoke_proposing_runner,
    },
    StepDefinition {
        pattern: "the change no longer waits for approval",
        handler: check_change_waits_no_longer,
    },
    StepDefinition {
        pattern: "the user denies it",
        handler: deny_change,
    },
    StepDefinition {
        pattern: "{string} keeps its old instructions",
        handler: check_old_instructions_kept,
    },
    StepDefinition {
        pattern: "the proposal is refused",
        handler: check_proposal_refused,
    },
    StepDefinition {
        pattern: "the user tells Agon {string}",
        handler: ask_first_through_agon,
    },
    StepDefinition {
        pattern: "{string} may be improved only after asking",
        handler: check_improved_only_after_asking,
    },
];
