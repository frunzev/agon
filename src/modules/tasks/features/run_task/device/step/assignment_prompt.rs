use super::earlier_rounds_prompt::describe_earlier_rounds;
use super::lost_conversation::retell_conversation;
use super::rules_section::tell_rules;
use super::step_opening::count_answered_messages;
use super::step_plan::StepPlan;
use super::step_prompt::{UpstreamResult, compose_step_prompt};
use crate::agents::Skill;
use crate::tasks::features::run_task::compose_open_request;
use crate::tasks::shared::{
    ChatAuthor, ChatMessage, Run, RunAssignment, RunStep,
};

pub(crate) const SECTION_SEPARATOR: &str = "\n\n";
pub(crate) const UNREAD_MESSAGES_HEADING: &str = "## Messages from the person";

#[derive(Clone, Copy, Debug)]
pub struct StepFolders<'folders> {
    pub names: &'folders [String],
    pub sections: &'folders [String],
    pub are_in_sandbox: bool,
}

#[must_use]
pub fn compose_assignment_prompt(
    step: &StepPlan,
    assignment: &RunAssignment,
    folders: StepFolders<'_>,
    skills: &[&Skill],
) -> String {
    let run = &assignment.run;
    let upstream_results = collect_upstream_results(step, run);
    let mut sections = vec![compose_step_prompt(
        &step.instruction,
        &assignment.task.details,
        folders.names,
        skills,
        &upstream_results,
    )];
    sections.extend(tell_rules(assignment));
    sections.extend_from_slice(folders.sections);
    if let Some(earlier_rounds) = describe_own_earlier_rounds(step, run) {
        sections.push(earlier_rounds);
    }
    if !folders.names.is_empty() {
        sections.push(compose_open_request(folders.are_in_sandbox));
    }
    if let Some(conversation) = retell_to_new_agent(step, assignment) {
        sections.push(conversation);
    }
    let unread_messages = list_unread_messages(assignment);
    if !unread_messages.is_empty() {
        sections.push(UNREAD_MESSAGES_HEADING.to_owned());
        sections.extend(unread_messages);
    }
    sections.join(SECTION_SEPARATOR)
}

fn retell_to_new_agent(
    step: &StepPlan,
    assignment: &RunAssignment,
) -> Option<String> {
    let run = &assignment.run;
    let was_started_before =
        run.log.iter().any(|line| line.step_name == step.name);
    let has_person_written = run
        .chat
        .iter()
        .any(|message| message.author == ChatAuthor::You);
    if !was_started_before || !has_person_written {
        return None;
    }

    let read_messages = list_answered_messages(assignment)
        .take_while(|message| message.read_at.is_some())
        .count();
    retell_conversation(&run.chat, read_messages)
}

fn list_answered_messages(
    assignment: &RunAssignment,
) -> impl Iterator<Item = &ChatMessage> {
    let answered_messages = count_answered_messages(assignment);
    assignment
        .run
        .chat
        .iter()
        .filter(|message| message.author == ChatAuthor::You)
        .take(answered_messages)
}

fn list_unread_messages(assignment: &RunAssignment) -> Vec<String> {
    let mut unread_messages = Vec::new();
    for message in list_answered_messages(assignment) {
        if message.read_at.is_none() {
            unread_messages.push(message.text.clone());
        }
    }
    unread_messages
}

fn describe_own_earlier_rounds(step: &StepPlan, run: &Run) -> Option<String> {
    let own_step = find_run_step(run, &step.name)?;
    describe_earlier_rounds(&own_step.earlier_rounds, step.loop_round_limit)
}

pub fn find_run_step<'run>(
    run: &'run Run,
    step_name: &str,
) -> Option<&'run RunStep> {
    run.steps.iter().find(|run_step| run_step.name == step_name)
}

fn collect_upstream_results(
    step: &StepPlan,
    run: &Run,
) -> Vec<UpstreamResult> {
    let mut upstream_results = Vec::new();
    for run_step in &run.steps {
        let is_upstream = step.upstream_step_names.contains(&run_step.name);
        if let (true, Some(result)) = (is_upstream, &run_step.result) {
            upstream_results.push(UpstreamResult {
                step_name: run_step.name.clone(),
                final_message: result.clone(),
            });
        }
    }
    if let Some(looped_result) = find_looped_result(step, run) {
        upstream_results.push(looped_result);
    }
    upstream_results
}

fn find_looped_result(step: &StepPlan, run: &Run) -> Option<UpstreamResult> {
    let own_step = find_run_step(run, &step.name);
    let loop_source = own_step?.loop_source.as_ref()?;
    let source_step = find_run_step(run, loop_source)?;
    let last_round = source_step.earlier_rounds.last()?;
    let final_message = last_round.result.clone()?;
    Some(UpstreamResult {
        step_name: loop_source.clone(),
        final_message,
    })
}
