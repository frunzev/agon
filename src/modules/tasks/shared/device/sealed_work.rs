use agon_shared::encryption::{
    WorkspaceKey, seal_address, seal_name, seal_text,
};

use super::sealed_log_lines::{
    TextConversion, convert_log_line_texts, convert_texts,
};
use super::sealed_tasks::open_task;
use crate::agents::{Skill, open_rule, open_skill};
use crate::devices::NodeError;
use crate::projects::open_project;
use crate::tasks::shared::{
    AgentQuestion, ChatMessage, EarlierStepRound, LogLine, RepositoryPatch,
    Run, RunAssignment, RunEvent, RunFailure, RunStep,
};
use crate::workflows::open_workflow;
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

pub fn seal_chat_message(
    workspace_key: &WorkspaceKey,
    message: &ChatMessage,
) -> Result<ChatMessage, NodeError> {
    Ok(ChatMessage {
        text: seal_text(workspace_key, &message.text)?,
        ..message.clone()
    })
}

pub fn open_chat_message(
    keyring: &WorkspaceKeyring,
    message: &ChatMessage,
) -> Result<ChatMessage, NodeError> {
    Ok(ChatMessage {
        text: keyring.open_text(&message.text)?,
        ..message.clone()
    })
}

pub fn seal_log_line(
    workspace_key: &WorkspaceKey,
    line: &LogLine,
) -> Result<LogLine, NodeError> {
    let seal = |text: &str| Ok(seal_text(workspace_key, text)?);
    convert_log_line_texts(line, &seal)
}

pub fn open_log_line(
    keyring: &WorkspaceKeyring,
    line: &LogLine,
) -> Result<LogLine, NodeError> {
    let open = |text: &str| Ok(keyring.open_text(text)?);
    convert_log_line_texts(line, &open)
}

pub fn open_run(
    keyring: &WorkspaceKeyring,
    run: &Run,
) -> Result<Run, NodeError> {
    let mut opened_log = Vec::new();
    for line in &run.log {
        opened_log.push(open_log_line(keyring, line)?);
    }
    let mut opened_chat = Vec::new();
    for message in &run.chat {
        opened_chat.push(open_chat_message(keyring, message)?);
    }
    let mut opened_steps = Vec::new();
    for step in &run.steps {
        opened_steps.push(open_step(keyring, step)?);
    }
    let worktree_branch = match &run.worktree_branch {
        Some(branch) => Some(keyring.open_name(branch)?),
        None => None,
    };
    let failure = run.failure.as_ref().map(|failure| RunFailure {
        reason: keyring.open_names_within(&failure.reason),
        ..failure.clone()
    });
    Ok(Run {
        worktree_branch,
        failure,
        steps: opened_steps,
        log: opened_log,
        chat: opened_chat,
        ..run.clone()
    })
}

fn open_step(
    keyring: &WorkspaceKeyring,
    step: &RunStep,
) -> Result<RunStep, NodeError> {
    let open = |text: &str| Ok(keyring.open_text(text)?);
    let question = match &step.question {
        Some(question) => Some(convert_question_texts(question, &open)?),
        None => None,
    };
    let mut opened_rounds = Vec::new();
    for round in &step.earlier_rounds {
        opened_rounds.push(EarlierStepRound {
            result: open_optional_text(keyring, round.result.as_ref())?,
            ..round.clone()
        });
    }
    Ok(RunStep {
        result: open_optional_text(keyring, step.result.as_ref())?,
        earlier_rounds: opened_rounds,
        slash_commands: convert_texts(&step.slash_commands, &open)?,
        question,
        ..step.clone()
    })
}

fn convert_question_texts(
    question: &AgentQuestion,
    convert_text: &TextConversion,
) -> Result<AgentQuestion, NodeError> {
    Ok(AgentQuestion {
        text: convert_text(&question.text)?,
        choices: convert_texts(&question.choices, convert_text)?,
        asked_at: question.asked_at,
    })
}

fn open_optional_text(
    keyring: &WorkspaceKeyring,
    sealed_text: Option<&String>,
) -> Result<Option<String>, NodeError> {
    let Some(sealed_text) = sealed_text else {
        return Ok(None);
    };
    Ok(Some(keyring.open_text(sealed_text)?))
}

pub fn seal_run_event(
    workspace_key: &WorkspaceKey,
    event: &RunEvent,
) -> Result<RunEvent, NodeError> {
    let seal = |text: &str| Ok(seal_text(workspace_key, text)?);
    let sealed_event = match event {
        RunEvent::LogAppended { line } => RunEvent::LogAppended {
            line: seal_log_line(workspace_key, line)?,
        },
        RunEvent::ChatAppended { message } => RunEvent::ChatAppended {
            message: seal_chat_message(workspace_key, message)?,
        },
        RunEvent::StepResultRecorded {
            step_name,
            result,
            outcome,
        } => RunEvent::StepResultRecorded {
            step_name: step_name.clone(),
            result: seal_text(workspace_key, result)?,
            outcome: outcome.clone(),
        },
        RunEvent::UnfinishedWorkSaved { step_name, changes } => {
            RunEvent::UnfinishedWorkSaved {
                step_name: step_name.clone(),
                changes: seal_patches(workspace_key, changes)?,
            }
        }
        RunEvent::SlashCommandsListed {
            step_name,
            commands,
        } => RunEvent::SlashCommandsListed {
            step_name: step_name.clone(),
            commands: convert_texts(commands, &seal)?,
        },
        RunEvent::QuestionAsked {
            step_name,
            question,
        } => RunEvent::QuestionAsked {
            step_name: step_name.clone(),
            question: convert_question_texts(question, &seal)?,
        },
        RunEvent::WorktreeCreated { branch } => RunEvent::WorktreeCreated {
            branch: seal_name(&[workspace_key], branch)?,
        },
        RunEvent::Failed { failure } => RunEvent::Failed {
            failure: RunFailure {
                reason: seal_name(&[workspace_key], &failure.reason)?,
                ..failure.clone()
            },
        },
        other_event => other_event.clone(),
    };
    Ok(sealed_event)
}

fn seal_patches(
    workspace_key: &WorkspaceKey,
    changes: &[RepositoryPatch],
) -> Result<Vec<RepositoryPatch>, NodeError> {
    let mut sealed_changes = Vec::new();
    for change in changes {
        sealed_changes.push(RepositoryPatch {
            address: seal_address(&[workspace_key], &change.address)?,
            patch: seal_text(workspace_key, &change.patch)?,
            ..change.clone()
        });
    }
    Ok(sealed_changes)
}

fn open_patches(
    keyring: &WorkspaceKeyring,
    changes: &[RepositoryPatch],
) -> Result<Vec<RepositoryPatch>, NodeError> {
    let mut opened_changes = Vec::new();
    for change in changes {
        opened_changes.push(RepositoryPatch {
            address: keyring.open_address(&change.address)?,
            patch: keyring.open_text(&change.patch)?,
            ..change.clone()
        });
    }
    Ok(opened_changes)
}

fn name_unreadable<Opened>(
    kind: &'static str,
    name: &str,
    opening: Result<Opened, UnreadableSealedText>,
) -> Result<Opened, NodeError> {
    opening.map_err(|UnreadableSealedText| NodeError::UnreadableItem {
        kind,
        name: name.to_owned(),
    })
}

pub fn open_run_assignment(
    keyring: &WorkspaceKeyring,
    assignment: &RunAssignment,
) -> Result<RunAssignment, NodeError> {
    let own_keyring = &keyring.narrowed_to(assignment.workspace_id)?;
    let mut opened_workflow = None;
    if let Some(workflow) = &assignment.workflow {
        let opening = open_workflow(keyring, workflow);
        let name = &workflow.name;
        opened_workflow = Some(name_unreadable("workflow", name, opening)?);
    }
    let mut opened_skills = Vec::new();
    for skill in &assignment.skills {
        let skill_without_history = Skill {
            history: Vec::new(),
            ..skill.clone()
        };
        let opening = open_skill(keyring, &skill_without_history);
        opened_skills.push(name_unreadable("skill", &skill.name, opening)?);
    }
    let mut opened_rules = Vec::new();
    for rule in &assignment.rules {
        let opening = open_rule(keyring, rule);
        opened_rules.push(name_unreadable("rule", &rule.title, opening)?);
    }
    let opened_project = match &assignment.project {
        Some(project) => Some(open_project(own_keyring, project)?),
        None => None,
    };
    Ok(RunAssignment {
        step_name: assignment.step_name.clone(),
        run: open_run(own_keyring, &assignment.run)?,
        task: open_task(own_keyring, &assignment.task)?,
        workspace_id: assignment.workspace_id,
        workspace_approval_policy: assignment.workspace_approval_policy,
        project: opened_project,
        workflow: opened_workflow,
        skills: opened_skills,
        rules: opened_rules,
        follow_up: assignment.follow_up,
        protected_files: assignment.protected_files.clone(),
        unfinished_work: open_patches(
            own_keyring,
            &assignment.unfinished_work,
        )?,
        run_token: assignment.run_token.clone(),
        workspace_proofs: assignment.workspace_proofs.clone(),
    })
}
