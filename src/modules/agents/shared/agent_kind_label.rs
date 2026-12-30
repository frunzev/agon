use super::agent_kind::AgentKind;

#[must_use]
pub const fn label_agent_kind(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::ClaudeCode => "claude-code",
        AgentKind::Codex => "codex",
        AgentKind::GeminiCli => "gemini-cli",
    }
}

#[must_use]
pub const fn describe_agent_kind(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::ClaudeCode => "Claude Code",
        AgentKind::Codex => "Codex",
        AgentKind::GeminiCli => "Gemini CLI",
    }
}
