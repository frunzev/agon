use agon_shared::processes::CommandSpecification;

use super::sandbox_engine::{NEUTRAL_TIME_ZONE, SandboxEngine};

pub const SANDBOX_HOME_DIRECTORY: &str = "/home/agent";
pub const SANDBOX_WORKSPACE_DIRECTORY: &str = "/home/agent/workspace";
const START_SCRIPT: &str = include_str!("start_in_sandbox.sh");
const SCRIPT_NAME: &str = "agon";
const ENCRYPTED_WEB_PORT: &str = "443";
const SITE_SEPARATOR: &str = ",";
const LENDS_NOTHING_OPTIONS: [&str; 6] = [
    "--skills",
    "off",
    "--static-mcp",
    "none",
    "--no-progress",
    "--env",
];
const SAME_SIZE_EVERYWHERE: [&str; 4] = ["--cpus", "2", "--memory", "4g"];
pub const PRIVATE_PLACES: [&str; 16] = [
    "localhost",
    "host.docker.internal",
    "gateway.docker.internal",
    "mcp-gateway.docker.internal",
    "model-runner.docker.internal",
    "0.0.0.0/8",
    "10.0.0.0/8",
    "100.64.0.0/10",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.0.0.0/24",
    "192.168.0.0/16",
    "198.18.0.0/15",
    "224.0.0.0/3",
    "::/0",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentInput {
    Closed,
    Open,
}

impl AgentInput {
    const fn name(self) -> &'static str {
        match self {
            Self::Closed => "closed",
            Self::Open => "open",
        }
    }
}

impl SandboxEngine {
    #[must_use]
    pub fn describe_creation(&self, machine: &str) -> CommandSpecification {
        let mut words = vec!["create", "shell", "--name", machine];
        if !self.image.is_empty() {
            words.extend(["--template", &self.image, "--pull", "never"]);
        }
        words.extend(SAME_SIZE_EVERYWHERE);
        words.extend(LENDS_NOTHING_OPTIONS);
        let time_zone = format!("TZ={NEUTRAL_TIME_ZONE}");
        words.push(&time_zone);
        for place in PRIVATE_PLACES {
            words.extend(["--deny-network", place]);
        }
        self.describe_words(&words)
    }

    #[must_use]
    pub fn describe_opening(
        &self,
        machine: &str,
        hosts: &[String],
    ) -> CommandSpecification {
        let sites = list_sites(hosts).join(SITE_SEPARATOR);
        let start = ["policy", "allow", "network", "--sandbox", machine];
        let mut words = start.to_vec();
        words.push(&sites);
        self.describe_words(&words)
    }

    #[must_use]
    pub fn describe_machine_rules(
        &self,
        machine: &str,
    ) -> CommandSpecification {
        self.describe_words(&["policy", "ls", machine, "--json"])
    }

    #[must_use]
    pub fn describe_removal(&self, machine: &str) -> CommandSpecification {
        self.describe_words(&["rm", "--force", machine])
    }

    #[must_use]
    pub fn describe_stop(&self, machine: &str) -> CommandSpecification {
        self.describe_words(&["stop", machine])
    }

    #[must_use]
    pub fn describe_machine_search(&self) -> CommandSpecification {
        self.describe_words(&["ls", "--quiet"])
    }

    #[must_use]
    pub fn describe_script(
        &self,
        machine: &str,
        script: &str,
        words: &[&str],
    ) -> CommandSpecification {
        let start = ["exec", "--interactive", "--no-progress", "--workdir"];
        let mut all_words = start.to_vec();
        all_words.extend([SANDBOX_WORKSPACE_DIRECTORY, machine]);
        all_words.extend(["sh", "-c", script, SCRIPT_NAME]);
        all_words.extend(words);
        self.describe_words(&all_words)
    }

    #[must_use]
    pub fn describe_agent_start(
        &self,
        machine: &str,
        input: AgentInput,
        agent: &CommandSpecification,
    ) -> CommandSpecification {
        let mut words = vec![input.name(), agent.program.as_str()];
        words.extend(agent.arguments.iter().map(String::as_str));
        self.describe_script(machine, START_SCRIPT, &words)
    }

    #[must_use]
    pub fn describe_terminal(
        &self,
        machine: &str,
        words: &[&str],
    ) -> CommandSpecification {
        let start = ["exec", "--interactive", "--tty", "--no-progress"];
        let mut all_words = start.to_vec();
        all_words.extend(["--workdir", SANDBOX_WORKSPACE_DIRECTORY, machine]);
        all_words.extend(words);
        self.describe_words(&all_words)
    }

    #[must_use]
    pub fn describe_words(&self, words: &[&str]) -> CommandSpecification {
        let arguments: Vec<String> =
            words.iter().map(ToString::to_string).collect();
        self.describe_command(&arguments)
    }
}

#[must_use]
pub fn list_sites(hosts: &[String]) -> Vec<String> {
    let mut sites = Vec::new();
    for host in hosts {
        let site = format!("{host}:{ENCRYPTED_WEB_PORT}");
        if !sites.contains(&site) {
            sites.push(site);
        }
    }
    sites
}
