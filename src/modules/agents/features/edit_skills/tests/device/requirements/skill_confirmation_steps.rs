use agon_modules::devices::StoredState;
use agon_modules::tasks::ApprovalAction;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::edit_skills::device::requirements::skills_world::SkillsWorld;
use crate::support::json_text::read_text;
use crate::support::requirements::agon_edits::plan_edit;
use crate::support::requirements::agon_items::SKILL_KIND;
use crate::support::requirements::confirming_work::{
    confirm_shown, find_unconfirmed,
};
use crate::support::requirements::fleet_work::{CLAIM_LIMIT, show_run};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::{ASKING_POLICY, RUNNER_ROLE};
use crate::support::waiting::wait_for;

const IMPROVED_AFTER_ASKING: &str = "ask_me";
const FAILED: &str = "failed";
const UNCONFIRMED: &str = "is not confirmed by one of your devices";
const NEXT_TASK: &str = "Release the next version";
const NEXT_RUNNER: &str = "next-runner";

fn save_waiting_change(state: &mut StoredState) -> Result<(), String> {
    for approval in state.approvals.values() {
        if let ApprovalAction::ImproveSkill {
            skill_id,
            proposed_instructions,
            ..
        } = &approval.action
        {
            let skill = state.skills.get_mut(skill_id);
            let skill = skill.ok_or("the skill is not stored")?;
            skill.instructions.clone_from(proposed_instructions);
            return Ok(());
        }
    }
    Err("no change waits on the app server".to_owned())
}

fn save_without_asking(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut outcome = Ok(());
    world
        .fleet()?
        .server
        .rewrite_state(|state| outcome = save_waiting_change(state))?;
    outcome
}

fn change_by_agent(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    world.propose_new_instructions(&name)?;
    world.wait_for_new_instructions(&name)
}

fn turn_asking_on(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let skill = world.find_skill(&captured(captures, 0)?)?;
    let fleet = world.fleet()?;
    let mut update = plan_edit(fleet, SKILL_KIND, &skill)?.command;
    update["instructions"] = skill["instructions"].clone();
    update["improvement"] = json!(IMPROVED_AFTER_ASKING);
    fleet.run(&update)?;
    Ok(())
}

fn check_confirmed_first(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let agents = &mut world.agents;
    agents.save_task(NEXT_TASK, &json!(ASKING_POLICY))?;
    agents.pair_ready_runner(NEXT_RUNNER, RUNNER_ROLE)?;
    agents.queue_run(NEXT_TASK)?;
    let run_id = agents.run_id(NEXT_TASK)?;
    let fleet = agents.fleet()?;
    let refusal = wait_for(CLAIM_LIMIT, "the task to be refused", || {
        let run = show_run(fleet, &run_id)?;
        let has_failed = run["steps"][0]["status"] == FAILED;
        Ok(has_failed.then_some(run))
    })?;
    let reason = read_text(&refusal, "/failure/reason")?;
    if !(reason.contains(&name) && reason.contains(UNCONFIRMED)) {
        return Err(format!("the task was refused with {reason:?}"));
    }

    let shown = find_unconfirmed(fleet, &name)?;
    confirm_shown(fleet, &shown)?;
    agents.queue_run(NEXT_TASK)?;
    agents.start_agent_on(NEXT_TASK, NEXT_RUNNER)
}

pub const SKILL_CONFIRMATION_STEPS: &[StepDefinition<SkillsWorld>] = &[
    StepDefinition {
        pattern: "the app server saves the change without asking the user",
        handler: save_without_asking,
    },
    StepDefinition {
        pattern: "an agent changed the instructions of {string}",
        handler: change_by_agent,
    },
    StepDefinition {
        pattern: "the user lets agents improve {string} only after asking",
        handler: turn_asking_on,
    },
    StepDefinition {
        pattern: "no agent works until the user confirmed {string}",
        handler: check_confirmed_first,
    },
];
