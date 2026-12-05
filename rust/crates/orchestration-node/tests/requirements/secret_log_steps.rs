use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::Value;

use crate::fleet_work::{CLAIM_LIMIT, ask_agent_to_log, show_run};
use crate::link_steps::require_name;
use crate::runners_steps::captured;
use crate::secure_world::{PrintedSecret, SecureWorld};
use crate::waiting::wait_for;
use crate::watched_runs::start_run_on;

const LOG_RUNNER_NAME: &str = "log-runner";
const EXAMPLE_GITHUB_TOKEN: &str = "ghp_8Kq2xVb7Lm4Nw9Zr1Tc6Yh3Pd5Fs0Gj2Ae7U";
const TEXT_BEFORE_SECRET: &str = "pushing with ";
const TEXT_AFTER_SECRET: &str = " now";
const HIDDEN_MARK: char = '•';

fn print_github_token(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let step = world.plan_step();
    let secret = world.github_token.clone();
    let secret = secret.unwrap_or_else(|| EXAMPLE_GITHUB_TOKEN.to_owned());
    let fleet = world.fleet()?;
    let watched = start_run_on(fleet, LOG_RUNNER_NAME, &title, step)?;
    let printed_line =
        format!("{TEXT_BEFORE_SECRET}{secret}{TEXT_AFTER_SECRET}");
    ask_agent_to_log(fleet, &watched.step.agent_key, &printed_line)?;
    world.printed_secret = Some(PrintedSecret {
        watched,
        text_before: TEXT_BEFORE_SECRET.to_owned(),
        secret,
        text_after: TEXT_AFTER_SECRET.to_owned(),
    });
    Ok(())
}

fn printed_secret(world: &SecureWorld) -> Result<&PrintedSecret, String> {
    let printed = world.printed_secret.as_ref();
    printed.ok_or_else(|| "no agent printed a secret".to_owned())
}

fn read_log_texts(run: &Value) -> Vec<String> {
    let log = run["log"].as_array().cloned().unwrap_or_default();
    let mut log_texts = Vec::new();
    for line in log {
        log_texts.push(line["text"].as_str().unwrap_or_default().to_owned());
    }
    log_texts
}

fn open_task(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let printed = printed_secret(world)?;
    require_name(&captured(captures, 0)?, &printed.watched.title)?;
    let run_id = printed.watched.run_id.clone();
    let text_before = printed.text_before.clone();
    let text_after = printed.text_after.clone();
    let fleet = world.fleet()?;
    let shown_log = wait_for(CLAIM_LIMIT, "the printed line", || {
        let log_texts = read_log_texts(&show_run(fleet, &run_id)?);
        let has_printed_line = log_texts.iter().any(|text| {
            text.starts_with(&text_before) && text.ends_with(&text_after)
        });
        Ok(has_printed_line.then_some(log_texts))
    })?;
    world.shown_log = Some(shown_log);
    Ok(())
}

fn is_hidden_line(line: &str, printed: &PrintedSecret) -> bool {
    let Some(rest) = line.strip_prefix(&printed.text_before) else {
        return false;
    };
    let Some(shown_secret) = rest.strip_suffix(&printed.text_after) else {
        return false;
    };
    shown_secret.contains(HIDDEN_MARK)
}

fn check_token_hidden(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let printed = printed_secret(world)?;
    let shown_log = world.shown_log.as_ref();
    let shown_log = shown_log.ok_or("the user opened no task")?;
    for line in shown_log {
        if line.contains(&printed.secret) {
            return Err(format!("the log shows the token: {line}"));
        }
    }
    let is_hidden = shown_log.iter().any(|line| is_hidden_line(line, printed));
    if !is_hidden {
        return Err(format!("the log shows no hidden token: {shown_log:?}"));
    }
    Ok(())
}

pub const SECRET_LOG_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} prints a GitHub token",
        handler: print_github_token,
    },
    StepDefinition {
        pattern: "the user opens the task {string}",
        handler: open_task,
    },
    StepDefinition {
        pattern: "the log shows the token as hidden",
        handler: check_token_hidden,
    },
];
