#[derive(Debug)]
pub struct AgentProgram {
    pub label: &'static str,
    pub kind: &'static str,
    pub program: &'static str,
    effort_option: &'static str,
    effort_value_start: &'static str,
}

impl AgentProgram {
    pub fn describe_effort(&self, effort: &str) -> (&'static str, String) {
        let value = format!("{}{effort}", self.effort_value_start);
        (self.effort_option, value)
    }
}

const AGENT_PROGRAMS: [AgentProgram; 3] = [
    AgentProgram {
        label: "Claude Code",
        kind: "claude_code",
        program: "claude",
        effort_option: "--effort",
        effort_value_start: "",
    },
    AgentProgram {
        label: "Codex",
        kind: "codex",
        program: "codex",
        effort_option: "-c",
        effort_value_start: "model_reasoning_effort=",
    },
    AgentProgram {
        label: "Gemini CLI",
        kind: "gemini_cli",
        program: "gemini",
        effort_option: "",
        effort_value_start: "",
    },
];

const MODEL_IDENTIFIERS: [(&str, &str); 11] = [
    ("Fable 5.2", "claude-fable-5-2"),
    ("Opus 5.6", "claude-opus-5-6"),
    ("Sonnet 5.6", "claude-sonnet-5-6"),
    ("Haiku 5.5", "claude-haiku-5-5"),
    ("GPT-6.3 Astra", "gpt-6.3-astra"),
    ("GPT-6.2 Sol", "gpt-6.2-sol"),
    ("GPT-6.1 Terra", "gpt-6.1-terra"),
    ("GPT-6 Luna", "gpt-6-luna"),
    ("Auto (Gemini 3)", "auto"),
    ("Gemini Pro", "pro"),
    ("Gemini Flash", "flash"),
];

const EFFORT_VALUES: [(&str, &str); 5] = [
    ("Low", "low"),
    ("Medium", "medium"),
    ("High", "high"),
    ("Extra high", "xhigh"),
    ("Max", "max"),
];

pub fn find_agent_program(
    label: &str,
) -> Result<&'static AgentProgram, String> {
    let found = AGENT_PROGRAMS.iter().find(|agent| agent.label == label);
    found.ok_or_else(|| format!("no agent is called {label}"))
}

pub fn identify_model(name: &str) -> Result<&'static str, String> {
    find_named_value(&MODEL_IDENTIFIERS, name)
}

pub fn identify_effort(name: &str) -> Result<&'static str, String> {
    find_named_value(&EFFORT_VALUES, name)
}

fn find_named_value(
    named_values: &'static [(&'static str, &'static str)],
    name: &str,
) -> Result<&'static str, String> {
    let found = named_values.iter().find(|(known, _)| *known == name);
    let (_, value) =
        found.ok_or_else(|| format!("nothing is called {name}"))?;
    Ok(value)
}
