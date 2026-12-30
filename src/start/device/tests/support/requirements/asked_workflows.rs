use serde_json::{Value, json};

use crate::support::json_text::read_text;
use crate::support::requirements::agon_items::{
    create_workflow_command, describe_step,
};
use crate::support::requirements::fleet_work::{find_step, show_run};
use crate::support::requirements::fleet_workflows::{
    agent_id_for, sign_workflow,
};
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflows_world::WorkflowsWorld;

const QUESTION: &str = "Is it ready?";

pub fn describe_question(number: usize, label: &str) -> Value {
    let id = agent_id_for(&number.to_string());
    let name = convert_label_to_step_name(label);
    let mut step = describe_step(&id, &name, QUESTION);
    step["step_kind"] = json!("person");
    step
}

pub fn create_asking_workflow(
    world: &mut WorkflowsWorld,
    workflow_label: &str,
    steps: &[Value],
    connections: &[Value],
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let name = convert_label_to_step_name(workflow_label);
    let mut create = create_workflow_command(fleet, &name, steps);
    create["connections"] = json!(connections);
    let created = fleet.run(&create)?;
    let workflow_id = read_text(&created, "/workflow/id")?;
    sign_workflow(fleet, &workflow_id)?;
    world.remember_workflow(workflow_label, workflow_id);
    Ok(())
}

pub fn find_open_question(
    world: &mut WorkflowsWorld,
) -> Result<Option<Value>, String> {
    let open_steps = world
        .fleet()?
        .run(&json!({ "command": "list_person_steps" }))?;
    Ok(open_steps.get(0).cloned())
}

pub fn answer_question(
    world: &mut WorkflowsWorld,
    question: &Value,
    answer: &str,
) -> Result<(), String> {
    world.fleet()?.run(&json!({
        "command": "answer_person_step",
        "run_id": question["run_id"],
        "step_name": question["step_name"],
        "answer": answer,
    }))?;
    Ok(())
}

pub fn read_run(
    world: &mut WorkflowsWorld,
    workflow_label: &str,
) -> Result<Value, String> {
    let run_id = world.start_run(workflow_label)?;
    show_run(world.fleet()?, &run_id)
}

pub fn read_step<'run>(
    run: &'run Value,
    label: &str,
) -> Result<&'run Value, String> {
    let step_name = convert_label_to_step_name(label);
    find_step(run, &step_name)
        .ok_or_else(|| format!("the run has no step {step_name}"))
}
