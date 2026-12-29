use std::fmt::Display;
use std::sync::Arc;

use orchestration_hub::agent_command::ClaudeControlCommand;
use orchestration_hub::agent_output::AgentOutputReader;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::piped_process::{PipedProcess, start_piped_process};
use orchestration_hub::process_supervisor::{
    ProcessExit, RunningProcess, start_process,
};
use orchestration_hub::workspace_mounts::locate_task_folder_seen_by_agent;

use crate::agent_transcript::AgentTranscript;
use crate::attached_file_placing::place_attached_files;
use crate::branch_pusher::BranchPusher;
use crate::cancellation_watch::wait_until_cancelled;
use crate::ended_process::wait_for_exit;
use crate::output_relay::{RelayEnding, RelayedOutput, relay_agent_output};
use crate::permission_relay::relay_answering_permissions;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::runner_server::RunnerServer;
use crate::step_command::{StepCommand, build_step_command};
use crate::step_outcome::ask_for_outcome;
use crate::step_plan::StepPlan;
use crate::time_limit::finish_in_time;
use crate::user_message_watch::wait_for_new_user_messages;

// A sandbox reports a signal the way a shell does.
const SIGNAL_CODE_START: u32 = 128;

pub(crate) enum AgentEnding {
    Succeeded(AgentTranscript),
    Failed(String),
    NeverStarted(String),
    Cancelled,
}

pub(crate) async fn invoke_agent<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    prompt: &str,
    session: Option<&str>,
    answered_messages: usize,
) -> Result<AgentEnding, RunError> {
    let placed_prompt = place_attached_files(context, prompt).await;
    let prompt = ask_for_outcome(&placed_prompt, &step.outcome_choices);
    let mounts = &context.workspace.mounts;
    let built_command = build_step_command(
        &context.sandbox,
        mounts,
        &step.choice,
        step.approval_policy,
        &context.protected_files,
        &prompt,
        session,
    )?;
    let step_command = match &context.guard {
        Some(guard) => guard.protect(built_command, mounts)?,
        None => built_command,
    };
    let task_folder =
        locate_task_folder_seen_by_agent(context.sandbox.kind, mounts);
    let output_reader =
        AgentOutputReader::new(step.choice.agent, &task_folder);
    let task_files = Arc::clone(&context.task_files);
    let relayed = RelayedOutput::new(output_reader, answered_messages)
        .working_on(task_files);
    let relayed = match session {
        Some(_) => relayed.resuming_session(),
        None => relayed,
    };

    match step_command {
        StepCommand::PromptInArguments(command) => {
            run_deciding_by_flags(context, step, &command, relayed).await
        }
        StepCommand::PromptOnInput(control) => {
            run_asking_the_person(context, step, control, relayed).await
        }
    }
}

async fn run_deciding_by_flags<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    command: &CommandSpecification,
    relayed: RelayedOutput,
) -> Result<AgentEnding, RunError> {
    let mut process = start_process(command)?;
    let server = context.server.as_ref();
    let cancellation = wait_until_cancelled(
        server,
        &context.step_in_work,
        context.cancellation_check_interval,
    );
    let answered_messages = relayed.transcript.answered_messages;
    let new_user_messages =
        wait_for_new_user_messages(context, answered_messages);
    let relaying = relay_agent_output(
        server,
        context.run_id,
        &step.name,
        relayed,
        &mut process.output_lines,
        cancellation,
        new_user_messages,
    );
    let relaying = Box::pin(async { relaying.await.map_err(RunError::from) });
    let relayed = finish_in_time(context.time_limit.as_ref(), relaying).await;
    finish_agent(process, relayed).await
}

async fn run_asking_the_person<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    control: ClaudeControlCommand,
    relayed: RelayedOutput,
) -> Result<AgentEnding, RunError> {
    let PipedProcess {
        mut process,
        input_lines,
    } = start_piped_process(&control.command)?;
    let relaying = relay_answering_permissions(
        context,
        step,
        relayed,
        &mut process.output_lines,
        input_lines,
        control.prompt_line,
    );
    let relayed =
        finish_in_time(context.time_limit.as_ref(), Box::pin(relaying)).await;
    finish_agent(process, relayed).await
}

async fn finish_agent(
    mut process: RunningProcess,
    relayed: Result<RelayEnding, RunError>,
) -> Result<AgentEnding, RunError> {
    match relayed {
        Ok(RelayEnding::OutputEnded(transcript)) => {
            let exit = wait_for_exit(&mut process).await?;
            Ok(describe_agent_ending(exit, transcript))
        }
        Ok(RelayEnding::Cancelled) => {
            stop_and_reap(process).await?;
            Ok(AgentEnding::Cancelled)
        }
        Ok(RelayEnding::NewUserMessages(transcript_so_far)) => {
            stop_and_reap(process).await?;
            Ok(AgentEnding::Succeeded(transcript_so_far))
        }
        Err(problem) => {
            stop_and_reap(process).await?;
            Err(problem)
        }
    }
}

fn describe_agent_ending(
    exit: ProcessExit,
    transcript: AgentTranscript,
) -> AgentEnding {
    match exit {
        ProcessExit::Succeeded => AgentEnding::Succeeded(transcript),
        ProcessExit::FailedWithCode(code) => {
            let fallback = match code.checked_sub(SIGNAL_CODE_START) {
                Some(signal) if signal > 0 => describe_signal(signal),
                _ => format!("the agent exited with code {code}"),
            };
            fail_with_reason(transcript, fallback)
        }
        ProcessExit::KilledBySignal(signal) => {
            fail_with_reason(transcript, describe_signal(signal))
        }
    }
}

fn describe_signal(signal: impl Display) -> String {
    format!("the agent was stopped by signal {signal}")
}

fn fail_with_reason(
    transcript: AgentTranscript,
    fallback_reason: String,
) -> AgentEnding {
    let reason = transcript.failure_reason.unwrap_or(fallback_reason);
    if transcript.session.is_none() {
        return AgentEnding::NeverStarted(reason);
    }
    AgentEnding::Failed(reason)
}

async fn stop_and_reap(mut process: RunningProcess) -> Result<(), RunError> {
    process.stop()?;
    let _stopped_exit = wait_for_exit(&mut process).await?;
    Ok(())
}
