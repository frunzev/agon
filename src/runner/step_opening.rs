use orchestration_api::work::RunAssignment;
use orchestration_core::run::ChatAuthor;

use crate::agent_invocation::{AgentEnding, invoke_agent};
use crate::agent_transcript::AgentTranscript;
use crate::branch_pusher::BranchPusher;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::runner_server::RunnerServer;
use crate::step_plan::StepPlan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepOpening {
    FreshPrompt(String),
    ResumedSession {
        session: String,
        retold_conversation: String,
        folder_sections: Vec<String>,
    },
}

impl StepOpening {
    pub(crate) fn list_untold_sections(&self) -> Vec<String> {
        match self {
            Self::FreshPrompt(_) => Vec::new(),
            Self::ResumedSession {
                folder_sections, ..
            } => folder_sections.clone(),
        }
    }
}

#[must_use]
pub fn choose_step_opening(
    assignment: &RunAssignment,
    fresh_prompt: String,
    folder_sections: Vec<String>,
) -> StepOpening {
    let kept_session = &assignment.run.agent_session;
    match (&assignment.follow_up, kept_session) {
        (Some(_), Some(session)) => StepOpening::ResumedSession {
            session: session.clone(),
            retold_conversation: fresh_prompt,
            folder_sections,
        },
        _ => StepOpening::FreshPrompt(fresh_prompt),
    }
}

#[must_use]
pub fn count_answered_messages(assignment: &RunAssignment) -> usize {
    if let Some(follow_up) = &assignment.follow_up {
        return follow_up.answered_user_messages;
    }
    assignment
        .run
        .chat
        .iter()
        .filter(|message| message.author == ChatAuthor::You)
        .count()
}

pub(crate) async fn open_agent_conversation<
    S: RunnerServer,
    P: BranchPusher,
>(
    context: &RunContext<S, P>,
    step: &StepPlan,
    opening: &StepOpening,
    answered_messages: usize,
) -> Result<AgentEnding, RunError> {
    match opening {
        StepOpening::FreshPrompt(prompt) => {
            invoke_agent(context, step, prompt, None, answered_messages).await
        }
        StepOpening::ResumedSession { session, .. } => {
            let transcript = AgentTranscript {
                session: Some(session.clone()),
                answered_messages,
                ..AgentTranscript::default()
            };
            Ok(AgentEnding::Succeeded(transcript))
        }
    }
}
