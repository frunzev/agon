use agon_modules::agents::{
    AgentKind, OFFERED_AGENTS, SandboxSettings, detect_sandbox,
};
use proptest::prelude::*;
use proptest::sample::select;

const CLAUDE_CODE_SITES: &[&str] = &["anthropic.com", "claude.ai"];
const CODEX_SITES: &[&str] = &["openai.com", "chatgpt.com"];
const GEMINI_CLI_SITES: &[&str] = &["googleapis.com", "google.com"];

const fn list_sites_of(agent: AgentKind) -> &'static [&'static str] {
    match agent {
        AgentKind::ClaudeCode => CLAUDE_CODE_SITES,
        AgentKind::Codex => CODEX_SITES,
        AgentKind::GeminiCli => GEMINI_CLI_SITES,
    }
}

fn belongs_to_site(host: &str, site: &str) -> bool {
    host == site || host.ends_with(&format!(".{site}"))
}

fn any_agent() -> impl Strategy<Value = AgentKind> {
    select(vec![
        AgentKind::ClaudeCode,
        AgentKind::Codex,
        AgentKind::GeminiCli,
    ])
}

proptest! {
    #[test]
    fn test_allowed_hosts_property_only_offered_agents_reach_their_sites(
        agent in any_agent(),
    ) {
        let SandboxSettings::Container { allowed_hosts, .. } =
            detect_sandbox()
        else {
            return Err(TestCaseError::fail("a container is detected"));
        };
        let is_offered =
            OFFERED_AGENTS.iter().any(|offer| offer.agent == agent);

        for site in list_sites_of(agent) {
            let is_reachable = allowed_hosts
                .iter()
                .any(|host| belongs_to_site(host, site));
            prop_assert_eq!(is_reachable, is_offered, "{}", site);
        }
    }
}
