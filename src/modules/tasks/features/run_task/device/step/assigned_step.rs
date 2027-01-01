use super::assignment_prompt::{StepFolders, compose_assignment_prompt};
use super::rules_section::tell_rules_again;
use super::run_context::RunContext;
use super::run_workspace::RunWorkspace;
use super::step_execution::execute_step;
use super::step_opening::{choose_step_opening, count_answered_messages};
use super::step_plan::StepPlan;
use crate::agents::{
    Skill, locate_task_folder_seen_by_agent, select_step_skills,
};
use crate::projects::{BranchPusher, compose_newer_commits_section};
use crate::tasks::features::run_task::{
    AgentEnding, KeptPatch, RunOutcome, RunnerServer, UnfinishedWorkError,
    compose_saved_work_section, log_unjoined_work, report_step_failure,
};
use crate::tasks::shared::RunAssignment;

pub(crate) async fn run_assigned_step<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    assignment: &RunAssignment,
    step: &StepPlan,
) -> RunOutcome {
    let workspace = &context.workspace;
    let repository_folders = name_repository_folders(workspace);
    let mut folder_sections = compose_missed_commits(workspace);
    folder_sections.extend(hand_over_kept_patches(context).await);
    let skills = select_assigned_skills(step, assignment);
    let folders = StepFolders {
        names: &repository_folders,
        sections: &folder_sections,
        are_in_sandbox: context.sandbox_project.is_some(),
    };
    let prompt = compose_assignment_prompt(step, assignment, folders, &skills);
    let mut untold_sections = Vec::from_iter(tell_rules_again(assignment));
    untold_sections.extend(folder_sections);
    let opening = choose_step_opening(assignment, prompt, untold_sections);
    let answered_messages = count_answered_messages(assignment);
    let ending =
        execute_step(context, step, &skills, &opening, answered_messages)
            .await;

    match ending {
        AgentEnding::Succeeded(_) => RunOutcome::Finished,
        AgentEnding::Failed(reason) | AgentEnding::NeverStarted(reason) => {
            let server = context.server.as_ref();
            report_step_failure(server, context.run_id, &step.name, &reason)
                .await;
            RunOutcome::Failed
        }
        AgentEnding::Cancelled => RunOutcome::Cancelled,
    }
}

fn name_repository_folders(workspace: &RunWorkspace) -> Vec<String> {
    let mut folders = Vec::new();
    for checkout in &workspace.checkouts {
        folders.push(checkout.folder_name());
    }
    folders
}

fn compose_missed_commits(workspace: &RunWorkspace) -> Vec<String> {
    let mut sections = Vec::new();
    for checkout in &workspace.checkouts {
        if let Err(problem) = &checkout.newer_commits {
            sections.push(compose_newer_commits_section(
                &workspace.branch,
                &checkout.folder_name(),
                problem,
            ));
        }
    }
    sections
}

async fn hand_over_kept_patches<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
) -> Vec<String> {
    let mut sections = Vec::new();
    let kept_patches = context.workspace.kept_patches.iter();
    for kept in kept_patches.filter(|kept| kept.may_be_read_by_agents()) {
        match place_kept_patch(context, kept).await {
            Ok(()) => sections.push(compose_saved_work_section(kept)),
            Err(problem) => log_unjoined_work(context.run_id, &problem),
        }
    }
    sections
}

async fn place_kept_patch<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    kept: &KeptPatch,
) -> Result<(), UnfinishedWorkError> {
    let Some(project) = &context.sandbox_project else {
        return Ok(());
    };
    let mounts = &context.workspace.mounts;
    let seen_folder =
        locate_task_folder_seen_by_agent(context.sandbox.kind, mounts);
    let seen_file = seen_folder.join(kept.file_name());
    project
        .place_file(&seen_file, &kept.read_contents()?)
        .await?;
    Ok(())
}

fn select_assigned_skills<'assignment>(
    step: &StepPlan,
    assignment: &'assignment RunAssignment,
) -> Vec<&'assignment Skill> {
    let Some(project) = &assignment.project else {
        return Vec::new();
    };
    select_step_skills(
        step,
        &assignment.skills,
        project.workspace_id,
        project.id,
    )
}
