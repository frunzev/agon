use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::machine_roles_steps::observe_named_machine;
use crate::support::requirements::machine_roles_world::MachineRolesWorld;

const ACCOUNT_READS: [&str; 5] = [
    "status",
    "list_workspaces",
    "list_devices",
    "list_approvals",
    "list_person_steps",
];
const WORKSPACE_READS: [&str; 7] = [
    "list_projects",
    "list_workflows",
    "list_skills",
    "list_rules",
    "list_tasks",
    "list_jobs",
    "list_runners",
];

fn read_account_like_the_app(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = observe_named_machine(world, captures)?;
    let fleet = world.fleet()?;
    let mut reads = Vec::new();
    for command_name in ACCOUNT_READS {
        reads.push(json!({ "command": command_name }));
    }
    for command_name in WORKSPACE_READS {
        reads.push(json!({
            "command": command_name,
            "workspace_id": fleet.workspace_id,
        }));
    }

    let mut refusals = Vec::new();
    for read in reads {
        if let Err(refusal) = fleet.run_on_machine(&machine_name, &read) {
            refusals.push(format!("{}: {refusal}", read["command"]));
        }
    }
    world.refused_reads = Some(refusals);
    Ok(())
}

fn check_nothing_refused(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.refused_reads {
        Some(refusals) if refusals.is_empty() => Ok(()),
        Some(refusals) => Err(format!("the app is refused {refusals:?}")),
        None => Err("no app read the account".to_owned()),
    }
}

pub const APP_OPENING_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "the app on {string} reads the account",
        handler: read_account_like_the_app,
    },
    StepDefinition {
        pattern: "nothing of it is refused",
        handler: check_nothing_refused,
    },
];
