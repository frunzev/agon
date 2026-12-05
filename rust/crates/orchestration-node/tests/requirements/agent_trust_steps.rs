use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use orchestration_security::sealing::SEALED_TEXT_PREFIX;
use serde_json::{Value, json};

use crate::communication_world::{
    ApprovalAttempt, CommunicationWorld, StartedTask,
};
use crate::fleet_text::read_text;
use crate::fleet_work::{CLAIM_LIMIT, ask_agent_to_log, show_run};
use crate::runners_steps::captured;
use crate::waiting::wait_for;
use crate::watched_runs::start_run_on;

const LOG_RUNNER_NAME: &str = "log-runner";
const PUSH_REPOSITORY: &str = "github.com/acme/app";
const PUSH_BRANCH: &str = "fix-login";
const PUSH_COMMIT: &str = "4f7a2c1";
const ROLE_REFUSAL: &str = "only a client device can do this";

fn write_agent_log(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let log_text = captured(captures, 1)?;
    let step = world.plan_step();
    let fleet = world.fleet()?;
    let watched = start_run_on(fleet, LOG_RUNNER_NAME, &title, step)?;
    ask_agent_to_log(fleet, &watched.step.agent_key, &log_text)?;
    world.started_task = Some(StartedTask {
        title,
        run_id: watched.run_id,
        step: watched.step,
    });
    world.written_log = Some(log_text);
    Ok(())
}

fn written_run(
    world: &CommunicationWorld,
) -> Result<(String, String), String> {
    let task = world.started_task.as_ref().ok_or("no agent ran")?;
    let log_text = world.written_log.clone().ok_or("no agent logged")?;
    Ok((task.run_id.clone(), log_text))
}

fn holds_opened_line(run: &Value, log_text: &str) -> bool {
    let log = run["log"].as_array().cloned().unwrap_or_default();
    log.iter().any(|line| line["text"] == log_text)
}

fn wait_for_log_on_server(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (run_id, log_text) = written_run(world)?;
    let fleet = world.fleet()?;
    wait_for(CLAIM_LIMIT, "the log on the app server", || {
        let run = show_run(fleet, &run_id)?;
        Ok(holds_opened_line(&run, &log_text).then_some(()))
    })
}

fn check_log_sealed(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let (run_id, _log_text) = written_run(world)?;
    let stored_state = world.fleet()?.server.read_stored_state()?;
    let stored_run = stored_state
        .runs
        .values()
        .find(|record| record.run.id.0.to_string() == run_id)
        .ok_or("the app server holds no such run")?;
    let log = &stored_run.run.log;
    if log.is_empty() {
        return Err("the app server holds no log".to_owned());
    }
    for line in log {
        if !line.text.starts_with(SEALED_TEXT_PREFIX) {
            return Err(format!("a log line is stored as {}", line.text));
        }
    }
    Ok(())
}

fn try_to_approve_push(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let created = fleet.run_on_machine(
        &machine_name,
        &json!({
            "command": "create_approval",
            "run_id": null,
            "action": {
                "kind": "push_commits",
                "repository": PUSH_REPOSITORY,
                "branch": PUSH_BRANCH,
                "commits": [PUSH_COMMIT],
            },
        }),
    )?;
    let approval_id = read_text(&created, "/id")?;
    let decide = json!({
        "command": "decide_approval",
        "approval_id": approval_id,
        "decision": "approved",
    });
    let outcome = fleet.run_on_machine(&machine_name, &decide);
    world.approval_attempt = Some(ApprovalAttempt {
        approval_id,
        outcome,
    });
    Ok(())
}

fn is_still_waiting(approvals: &Value, approval_id: &str) -> bool {
    let listed = approvals["approvals"].as_array().cloned();
    listed.unwrap_or_default().iter().any(|entry| {
        let approval = &entry["approval"];
        approval["id"] == approval_id && approval["decision"].is_null()
    })
}

fn check_approval_refused(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let attempt = world.approval_attempt.as_ref();
    let attempt = attempt.ok_or("nobody tried to approve")?;
    let is_role_refusal = attempt
        .outcome
        .as_ref()
        .is_err_and(|refusal| refusal.contains(ROLE_REFUSAL));
    if !is_role_refusal {
        return Err(format!("the approval ended as {:?}", attempt.outcome));
    }
    let approval_id = attempt.approval_id.clone();
    let approvals = world.fleet()?.run(&json!({
        "command": "list_approvals",
    }))?;
    if !is_still_waiting(&approvals, &approval_id) {
        return Err(format!("the push is no longer waiting: {approvals}"));
    }
    Ok(())
}

pub const AGENT_TRUST_STEPS: &[StepDefinition<CommunicationWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} writes {string} to the log",
        handler: write_agent_log,
    },
    StepDefinition {
        pattern: "the log reaches the app server",
        handler: wait_for_log_on_server,
    },
    StepDefinition {
        pattern: "the app server holds the log only as ciphertext",
        handler: check_log_sealed,
    },
    StepDefinition {
        pattern: "{string} tries to approve a push",
        handler: try_to_approve_push,
    },
    StepDefinition {
        pattern: "the approval is refused",
        handler: check_approval_refused,
    },
];
