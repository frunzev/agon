use chrono::Utc;

use super::conversation::answer_user_messages;
use super::run_context::RunContext;
use super::step_opening::{StepOpening, open_agent_conversation};
use super::step_outcome::read_step_outcome;
use super::step_plan::StepPlan;
use crate::agents::Skill;
use crate::projects::{
    BranchPusher, Publishing, describe_step_start, note_in_log,
    publish_commits,
};
use crate::tasks::features::run_task::{
    AgentEnding, AgentTranscript, Departure, RunError, RunnerServer,
    describe_left_out_change, describe_uncommitted_file,
    hand_over_skill_improvements, keep_saving_unfinished_work, leave_worktree,
    leave_worktree_with_changes, send_run_events, step_status_changed,
};
use crate::tasks::shared::{RunEvent, StepStatus};

enum AgentWork {
    Finished(FinishedWork),
    Stopped(AgentEnding),
}

struct FinishedWork {
    transcript: AgentTranscript,
    outcome: Option<String>,
}

pub(crate) async fn execute_step<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    skills: &[&Skill],
    opening: &StepOpening,
    answered_messages: usize,
) -> AgentEnding {
    let attempt =
        work_with_agent(context, step, opening, answered_messages).await;
    let agent_work = match attempt {
        Ok(agent_work) => agent_work,
        Err(problem) => {
            AgentWork::Stopped(AgentEnding::Failed(problem.to_string()))
        }
    };
    let finished_work = match agent_work {
        AgentWork::Finished(finished_work) => finished_work,
        AgentWork::Stopped(ending) => {
            if let Some(project) = &context.sandbox_project {
                project.rescue().await;
            }
            leave_worktree(&context.workspace).await;
            return ending;
        }
    };

    if let Err(problem) = bring_changes_back(context, step).await {
        leave_worktree(&context.workspace).await;
        return AgentEnding::Failed(problem.to_string());
    }
    let finishing = finish_step(context, step, skills, finished_work).await;
    match finishing {
        Ok(ending) => ending,
        Err(RunError::Stopped) => AgentEnding::Cancelled,
        Err(problem) => AgentEnding::Failed(problem.to_string()),
    }
}

async fn bring_changes_back<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
) -> Result<(), RunError> {
    let Some(project) = &context.sandbox_project else {
        return Ok(());
    };
    project.bring_back().await?;
    let left_out = project.leave().await;
    if left_out.is_empty() {
        return Ok(());
    }
    let mut notes = Vec::new();
    for change in left_out {
        let note = describe_left_out_change(&change);
        notes.push(note_in_log(&step.name, &note, Utc::now()));
    }
    let server = context.server.as_ref();
    send_run_events(server, context.run_id, notes).await?;
    Ok(())
}

async fn work_with_agent<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    opening: &StepOpening,
    answered_messages: usize,
) -> Result<AgentWork, RunError> {
    let server = context.server.as_ref();
    let starting =
        describe_step_start(&step.name, step.approval_policy, Utc::now());
    send_run_events(server, context.run_id, starting).await?;

    let conversation =
        converse_with_agent(context, step, opening, answered_messages);
    let ending = tokio::select! {
        ending = conversation => ending?,
        never = keep_saving_unfinished_work(context, &step.name) => {
            match never {}
        }
    };
    let AgentEnding::Succeeded(transcript) = ending else {
        return Ok(AgentWork::Stopped(ending));
    };

    let outcome = read_step_outcome(step, &transcript)?;
    Ok(AgentWork::Finished(FinishedWork {
        transcript,
        outcome,
    }))
}

async fn converse_with_agent<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    opening: &StepOpening,
    answered_messages: usize,
) -> Result<AgentEnding, RunError> {
    let first_ending =
        open_agent_conversation(context, step, opening, answered_messages)
            .await?;
    answer_user_messages(context, step, opening, first_ending).await
}

async fn finish_step<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    skills: &[&Skill],
    finished_work: FinishedWork,
) -> Result<AgentEnding, RunError> {
    let leaving = leave_worktree_with_changes(
        &context.workspace,
        step,
        &context.protected_files,
    );
    let (departure, left_out) = leaving.await?;
    let is_cancelled = departure == Departure::LastOut
        && publish_commits(context, step).await? == Publishing::Cancelled;
    if is_cancelled {
        return Ok(AgentEnding::Cancelled);
    }

    let FinishedWork {
        transcript,
        outcome,
    } = finished_work;
    hand_over_skill_improvements(context, skills, &transcript).await;
    let mut finishing_events = vec![RunEvent::UnfinishedWorkSaved {
        step_name: step.name.clone(),
        changes: Vec::new(),
    }];
    for path in left_out {
        let note = describe_uncommitted_file(&path);
        finishing_events.push(note_in_log(&step.name, &note, Utc::now()));
    }
    if let Some(final_message) = &transcript.final_message {
        finishing_events.push(RunEvent::StepResultRecorded {
            step_name: step.name.clone(),
            result: final_message.clone(),
            outcome,
        });
    }
    finishing_events.push(step_status_changed(&step.name, StepStatus::Done));
    let server = context.server.as_ref();
    send_run_events(server, context.run_id, finishing_events).await?;
    Ok(AgentEnding::Succeeded(transcript))
}
