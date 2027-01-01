use agon_shared::encryption::seal_text;
use agon_shared::ids::RunId;

use crate::devices::{DeviceSession, NodeError};
use crate::tasks::shared::{
    AnswerPersonStepRequest, ChatMessage, OpenPersonStep, Run, SentMessage,
    open_run, write_message,
};
use crate::workflows::match_choice;

const ANSWER_FIELD: &str = "answer";
const OPEN_STEP_KIND: &str = "question";

#[derive(Clone, Copy, Debug)]
pub struct AskedQuestion<'question> {
    pub run_id: RunId,
    pub step_name: &'question str,
}

pub async fn list_open_person_steps(
    session: &DeviceSession,
) -> Result<Vec<OpenPersonStep>, NodeError> {
    let mut opened_steps = Vec::new();
    for open_step in session.client().list_person_steps().await? {
        let question = session.keyring.open_text(&open_step.question)?;
        let mut choices = Vec::new();
        for choice in &open_step.choices {
            choices.push(if open_step.is_agent_question {
                session.keyring.open_text(choice)?
            } else {
                choice.clone()
            });
        }
        opened_steps.push(OpenPersonStep {
            question,
            choices,
            ..open_step
        });
    }
    Ok(opened_steps)
}

pub async fn answer_person_step(
    session: &DeviceSession,
    question: AskedQuestion<'_>,
    answer: &str,
) -> Result<Run, NodeError> {
    if answer.trim().is_empty() {
        return Err(NodeError::EmptyText {
            field: ANSWER_FIELD,
        });
    }
    let client = session.client();
    let open_steps = client.list_person_steps().await?;
    let open_step = open_steps.iter().find(|open_step| {
        open_step.run_id == question.run_id
            && open_step.step_name == question.step_name
    });
    let Some(open_step) = open_step else {
        return Err(NodeError::NotFound {
            kind: OPEN_STEP_KIND,
            identifier: question.step_name.to_owned(),
        });
    };

    let choice = if open_step.is_agent_question {
        None
    } else {
        choose_answer(answer, &open_step.choices)?
    };
    let workspace_key = session.keyring.key_for(open_step.workspace_id)?;
    let sealed_answer = seal_text(workspace_key, answer)?;
    let for_step = Some(question.step_name.to_owned());
    let message = ChatMessage {
        for_step: for_step.clone(),
        ..write_message(sealed_answer.clone(), None)
    };
    let request = AnswerPersonStepRequest {
        answer: sealed_answer,
        choice,
        for_step,
        proof: Some(session.prove(&SentMessage {
            run_id: question.run_id,
            message: &message,
        })?),
    };
    let run = client
        .answer_person_step(question.run_id, question.step_name, &request)
        .await?;
    open_run(&session.keyring, &run)
}

fn choose_answer(
    answer: &str,
    choices: &[String],
) -> Result<Option<String>, NodeError> {
    if choices.is_empty() {
        return Ok(None);
    }
    match match_choice(answer, choices) {
        Some(choice) => Ok(Some(choice)),
        None => Err(NodeError::UnmatchedAnswer {
            choices: choices.to_vec(),
        }),
    }
}
