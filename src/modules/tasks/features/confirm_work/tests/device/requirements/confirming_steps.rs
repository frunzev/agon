use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::confirm_work::device::requirements::confirm_work_world::{
    ConfirmWorkWorld, rewrite_workspaces,
};
use crate::support::requirements::confirming_work::{
    confirm_shown, find_unconfirmed, list_unconfirmed,
};
use crate::support::requirements::fleet_work::wait_for_step_running_on;
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::watched_runs::plan_watched_step;

const CHANGED_MEANWHILE: &str = "changed";
const UNCONFIRMED: &str = "is not confirmed by one of your devices";

fn forget_every_proof(
    world: &mut ConfirmWorkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.rewrite(|state| {
        rewrite_workspaces(state, |workspace| {
            workspace["proofs"] = json!({});
        })?;
        for project in state.projects.values_mut() {
            project.proof = None;
        }
        for task in state.tasks.values_mut() {
            task.proof = None;
        }
        for record in state.workflows.values_mut() {
            let signed = record.last_signed.as_mut();
            let versions = [Some(&mut record.current), signed];
            for version in versions.into_iter().flatten() {
                if let Some(signature) = &mut version.signature {
                    signature.proof = None;
                }
            }
        }
        Ok(())
    })
}

fn confirm_everything(
    world: &mut ConfirmWorkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let waiting = list_unconfirmed(world.fleet()?)?;
    if waiting.is_empty() {
        return Err("nothing waits to be confirmed".into());
    }
    for shown in &waiting {
        confirm_shown(world.fleet()?, shown)?;
    }
    world.sign_workflow()
}

fn check_working(
    world: &mut ConfirmWorkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    world.task(&title)?;
    let run_id = world.run_id.clone().ok_or("the task did not start")?;
    let step = plan_watched_step();
    let fleet = world.fleet()?;
    let device_id = fleet.runner(&runner_name)?.device_id.clone();
    wait_for_step_running_on(fleet, &run_id, &step.name, &device_id)
}

fn check_nothing_waits(
    world: &mut ConfirmWorkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let waiting = list_unconfirmed(world.fleet()?)?;
    if waiting.is_empty() {
        return Ok(());
    }
    Err(format!("these still wait: {waiting:?}"))
}

fn show_to_confirm(
    world: &mut ConfirmWorkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.shown = Some(find_unconfirmed(world.fleet()?, &title)?);
    Ok(())
}

fn confirm_what_was_shown(
    world: &mut ConfirmWorkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shown = world.shown.take().ok_or("the app showed nothing")?;
    world.refusal = confirm_shown(world.fleet()?, &shown).err();
    Ok(())
}

fn change_text(
    world: &mut ConfirmWorkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.task(&captured(captures, 0)?)?;
    world.refusal = world.change_details().err();
    Ok(())
}

fn check_refusal(
    world: &ConfirmWorkWorld,
    wanted: &str,
) -> Result<(), String> {
    match &world.refusal {
        Some(refusal) if refusal.contains(wanted) => Ok(()),
        other => Err(format!("the app answered {other:?}")),
    }
}

fn check_refused_change(
    world: &mut ConfirmWorkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refusal(world, CHANGED_MEANWHILE)
}

fn check_refused_unconfirmed(
    world: &mut ConfirmWorkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_refusal(world, UNCONFIRMED)
}

pub const CONFIRMING_STEPS: &[StepDefinition<ConfirmWorkWorld>] = &[
    StepDefinition {
        pattern: "an earlier version of Agon saved everything",
        handler: forget_every_proof,
    },
    StepDefinition {
        pattern: "the user confirms everything that waits to be confirmed",
        handler: confirm_everything,
    },
    StepDefinition {
        pattern: "{string} works on {string}",
        handler: check_working,
    },
    StepDefinition {
        pattern: "nothing waits to be confirmed",
        handler: check_nothing_waits,
    },
    StepDefinition {
        pattern: "the app shows the user {string} to confirm",
        handler: show_to_confirm,
    },
    StepDefinition {
        pattern: "the user confirms what the app showed",
        handler: confirm_what_was_shown,
    },
    StepDefinition {
        pattern: "the user changes the text of {string}",
        handler: change_text,
    },
    StepDefinition {
        pattern: "the app refuses, because it changed in the meantime",
        handler: check_refused_change,
    },
    StepDefinition {
        pattern: "the app refuses, because it is not confirmed",
        handler: check_refused_unconfirmed,
    },
];
