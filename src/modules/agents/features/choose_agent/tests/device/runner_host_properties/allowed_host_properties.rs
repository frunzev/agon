use std::collections::BTreeSet;

use agon_modules::agents::{
    AgentKind, HostFacts, OFFERED_AGENTS, SandboxSettings,
    detect_container_sandbox,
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

fn any_host_facts() -> impl Strategy<Value = HostFacts> {
    ("[a-z]{1,8}", "[a-z0-9_]{1,8}", 1_usize..512).prop_map(
        |(operating_system, architecture, processor_count)| HostFacts {
            operating_system,
            architecture,
            processor_count,
            programs_found: BTreeSet::new(),
        },
    )
}

proptest! {
    #[test]
    fn test_allowed_hosts_property_only_offered_agents_reach_their_sites(
        agent in any_agent(),
        facts in any_host_facts(),
    ) {
        let SandboxSettings::Container { allowed_hosts, .. } =
            detect_container_sandbox(&facts)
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
