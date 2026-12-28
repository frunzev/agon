use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::run::StepStatus;
use orchestration_hub::claude_control::{
    ClaudeControlLine, ToolPermissionRequest, read_control_line,
    write_permission_answer,
};
use orchestration_hub::claude_questions::{
    read_claude_questions, write_question_answers,
};
use orchestration_hub::requested_action::describe_requested_action;
use orchestration_hub::workspace_mounts::locate_task_folder_seen_by_agent;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};

use crate::approval_asking::{ApprovalOutcome, ask_for_approval};
use crate::attached_file_placing::place_files_of_messages;
use crate::branch_pusher::BranchPusher;
use crate::cancellation_watch::wait_until_cancelled;
use crate::live_input::LiveInput;
use crate::output_relay::{
    RelayEnding, RelayedOutput, relay_line, stop_for_new_messages,
};
use crate::question_asking::{QuestionOutcome, ask_the_person};
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::run_events::{post_delivery, post_run_events, step_status_changed};
use crate::runner_server::RunnerServer;
use crate::step_outcome::ask_for_outcome;
use crate::step_plan::StepPlan;
use crate::user_message_watch::{NewUserMessages, wait_for_new_user_messages};

pub(crate) async fn relay_answering_permissions<
    S: RunnerServer,
    P: BranchPusher,
>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    relayed: RelayedOutput,
    output_lines: &mut UnboundedReceiver<String>,
    input_lines: UnboundedSender<String>,
    prompt_line: String,
) -> Result<RelayEnding, RunError> {
    let mut live_input = LiveInput::open(input_lines, prompt_line)?;

    let server = context.server.as_ref();
    let run_id = context.run_id;
    let cancellation = wait_until_cancelled(
        server,
        &context.step_in_work,
        context.cancellation_check_interval,
    );
    tokio::pin!(cancellation);
    let answered_messages = relayed.transcript.answered_messages;
    let new_user_messages =
        wait_for_new_user_messages(context, answered_messages);
    tokio::pin!(new_user_messages);
    let mut relayed = relayed;

    loop {
        let is_interruptible = live_input.is_interruptible();
        let next_line = tokio::select! {
            biased;
            () = &mut cancellation => return Ok(RelayEnding::Cancelled),
            new_messages = &mut new_user_messages, if is_interruptible => {
                let needs_restart =
                    changes_choice(&step.choice, &new_messages)
                        && relayed.can_stop_for_new_messages();
                if needs_restart {
                    let stopped = stop_for_new_messages(
                        server, run_id, &step.name, relayed,
                    );
                    return Ok(stopped.await?);
                }
                let answered_messages = new_messages.answered_messages;
                let interruption = interrupt_agent(
                    context, step, &mut live_input, new_messages,
                );
                interruption.await?;
                new_user_messages.set(wait_for_new_user_messages(
                    context, answered_messages,
                ));
                continue;
            }
            next_line = output_lines.recv() => next_line,
        };
        let Some(line) = next_line else {
            return Ok(RelayEnding::OutputEnded(relayed.transcript));
        };

        match read_control_line(&line) {
            ClaudeControlLine::PermissionRequest(request) => {
                let questions = read_claude_questions(&request);
                if !questions.is_empty() {
                    let answered_before = relayed.transcript.answered_messages;
                    let outcome = ask_the_person(
                        context,
                        &step.name,
                        &questions,
                        answered_before,
                    )
                    .await?;
                    let QuestionOutcome::Answered(given) = outcome else {
                        return Ok(RelayEnding::Cancelled);
                    };
                    let answers =
                        write_question_answers(&request, &given.answers);
                    live_input.send(answers)?;
                    relayed = relayed.having_answered(given.answered_messages);
                    new_user_messages.set(wait_for_new_user_messages(
                        context,
                        given.answered_messages,
                    ));
                    continue;
                }
                let outcome =
                    answer_permission(context, step, &request, &live_input)
                        .await?;
                if outcome == ApprovalOutcome::Cancelled {
                    return Ok(RelayEnding::Cancelled);
                }
                continue;
            }
            ClaudeControlLine::RequestAnswered(request_id) => {
                let delivered = live_input.deliver_answered(&request_id)?;
                if let Some(new_messages) = delivered {
                    let answered_messages = new_messages.answered_messages;
                    post_delivery(
                        server,
                        run_id,
                        &step.name,
                        answered_messages,
                    )
                    .await?;
                    relayed = relayed.having_answered(answered_messages);
                }
                continue;
            }
            ClaudeControlLine::TurnEnded => live_input.end_turn(),
            ClaudeControlLine::Other => {}
        }
        relayed =
            relay_line(server, run_id, &step.name, relayed, &line).await?;
    }
}

fn changes_choice(
    running_choice: &AgentChoice,
    new_messages: &NewUserMessages,
) -> bool {
    new_messages.choice.as_ref().is_some_and(|choice| {
        choice.has_same_subscription(running_choice)
            && choice != running_choice
    })
}

async fn interrupt_agent<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    live_input: &mut LiveInput,
    new_messages: NewUserMessages,
) -> Result<(), RunError> {
    let placed_messages = place_files_of_messages(context, new_messages).await;
    let prompt =
        ask_for_outcome(&placed_messages.prompt, &step.outcome_choices);
    live_input.interrupt(NewUserMessages {
        prompt,
        ..placed_messages
    })
}

async fn answer_permission<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    request: &ToolPermissionRequest,
    live_input: &LiveInput,
) -> Result<ApprovalOutcome, RunError> {
    let task_folder = locate_task_folder_seen_by_agent(
        context.sandbox.kind,
        &context.workspace.mounts,
    );
    let action =
        describe_requested_action(request, &task_folder.to_string_lossy());
    let outcome = ask_for_approval(context, &step.name, action).await?;
    let ApprovalOutcome::Decided(decision) = outcome else {
        return Ok(outcome);
    };

    let running = step_status_changed(&step.name, StepStatus::Running);
    let server = context.server.as_ref();
    post_run_events(server, context.run_id, vec![running]).await?;
    let answer = write_permission_answer(request, decision);
    live_input.send(answer)?;
    Ok(outcome)
}
