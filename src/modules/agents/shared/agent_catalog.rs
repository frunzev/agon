use agon_shared::refusals::InputProblem;
use serde::Serialize;
use thiserror::Error;

use super::agent_choice::{AgentChoice, AgentEffort};
use super::agent_kind::AgentKind;
use super::agent_kind_label::describe_agent_kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AgentModel {
    pub identifier: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct EffortLevel {
    pub value: AgentEffort,
    pub name: &'static str,
    pub detail: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct AgentOffer {
    pub agent: AgentKind,
    pub name: &'static str,
    pub models: &'static [AgentModel],
    pub default_model: &'static str,
    pub efforts: &'static [EffortLevel],
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum AgentChoiceProblem {
    #[error("{agent_name} has no model {model:?}")]
    UnknownModel {
        agent_name: &'static str,
        model: String,
    },
    #[error("{agent_name} knows no effort {}", .effort.name_for_programs())]
    UnknownEffort {
        agent_name: &'static str,
        effort: AgentEffort,
    },
}

impl InputProblem for AgentChoiceProblem {}

const EFFORT_LEVELS: &[EffortLevel] = &[
    EffortLevel {
        value: AgentEffort::Low,
        name: "Low",
        detail: "Quick, small changes",
    },
    EffortLevel {
        value: AgentEffort::Medium,
        name: "Medium",
        detail: "Everyday work",
    },
    EffortLevel {
        value: AgentEffort::High,
        name: "High",
        detail: "Hard problems",
    },
    EffortLevel {
        value: AgentEffort::ExtraHigh,
        name: "Extra high",
        detail: "Long work on its own",
    },
    EffortLevel {
        value: AgentEffort::Max,
        name: "Max",
        detail: "Slowest, uses the most",
    },
];

const CLAUDE_CODE_OFFER: AgentOffer = AgentOffer {
    agent: AgentKind::ClaudeCode,
    name: describe_agent_kind(AgentKind::ClaudeCode),
    models: &[
        AgentModel {
            identifier: "claude-fable-5-2",
            name: "Fable 5.2",
            detail: "Most capable",
        },
        AgentModel {
            identifier: "claude-opus-5-6",
            name: "Opus 5.6",
            detail: "Strong for daily coding",
        },
        AgentModel {
            identifier: "claude-sonnet-5-6",
            name: "Sonnet 5.6",
            detail: "Faster, costs less",
        },
        AgentModel {
            identifier: "claude-haiku-5-5",
            name: "Haiku 5.5",
            detail: "Fastest",
        },
    ],
    default_model: "claude-opus-5-6",
    efforts: EFFORT_LEVELS,
};

const CODEX_OFFER: AgentOffer = AgentOffer {
    agent: AgentKind::Codex,
    name: describe_agent_kind(AgentKind::Codex),
    models: &[
        AgentModel {
            identifier: "gpt-6.3-astra",
            name: "GPT-6.3 Astra",
            detail: "For demanding work",
        },
        AgentModel {
            identifier: "gpt-6.2-sol",
            name: "GPT-6.2 Sol",
            detail: "For everyday coding",
        },
        AgentModel {
            identifier: "gpt-6.1-terra",
            name: "GPT-6.1 Terra",
            detail: "Lighter work",
        },
        AgentModel {
            identifier: "gpt-6-luna",
            name: "GPT-6 Luna",
            detail: "Small tasks, works on every plan",
        },
    ],
    default_model: "gpt-6.2-sol",
    efforts: EFFORT_LEVELS,
};

const GEMINI_CLI_OFFER: AgentOffer = AgentOffer {
    agent: AgentKind::GeminiCli,
    name: describe_agent_kind(AgentKind::GeminiCli),
    models: &[
        AgentModel {
            identifier: "auto",
            name: "Auto (Gemini 3)",
            detail: "Picks Pro or Flash for you",
        },
        AgentModel {
            identifier: "pro",
            name: "Gemini Pro",
            detail: "For complex work",
        },
        AgentModel {
            identifier: "flash",
            name: "Gemini Flash",
            detail: "Faster",
        },
    ],
    default_model: "auto",
    efforts: &[],
};

pub const AGENT_CATALOG: [AgentOffer; 3] =
    [CLAUDE_CODE_OFFER, CODEX_OFFER, GEMINI_CLI_OFFER];

pub const OFFERED_AGENTS: [AgentOffer; 2] = [CLAUDE_CODE_OFFER, CODEX_OFFER];

#[must_use]
pub const fn find_agent_offer(agent: AgentKind) -> &'static AgentOffer {
    match agent {
        AgentKind::ClaudeCode => &CLAUDE_CODE_OFFER,
        AgentKind::Codex => &CODEX_OFFER,
        AgentKind::GeminiCli => &GEMINI_CLI_OFFER,
    }
}

pub fn check_agent_choice(
    choice: &AgentChoice,
) -> Result<(), AgentChoiceProblem> {
    let offer = find_agent_offer(choice.agent);
    if let Some(model) = &choice.model {
        let is_offered =
            offer.models.iter().any(|known| known.identifier == model);
        if !is_offered {
            return Err(AgentChoiceProblem::UnknownModel {
                agent_name: offer.name,
                model: model.clone(),
            });
        }
    }
    if let Some(effort) = choice.effort {
        let is_known = offer.efforts.iter().any(|known| known.value == effort);
        if !is_known {
            return Err(AgentChoiceProblem::UnknownEffort {
                agent_name: offer.name,
                effort,
            });
        }
    }
    Ok(())
}
