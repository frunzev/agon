use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};

use orchestration_api::work::RunEvent;
use orchestration_core::workspace::AgentAccess;
use orchestration_hub::run_network_commands::describe_network_creations;
use orchestration_hub::sandbox::ContainerEngine;
use orchestration_runner::run_executor::RunOutcome;
use orchestration_runner::runner::run_runner;
use tempfile::TempDir;
use tokio::runtime::Runtime;
use tokio::time::sleep;

use crate::executor_support::execute_and_read_events;
use crate::fake_server::FakeServer;
use crate::scripted_agent::ScriptedAgent;
use crate::simulated_engine::SimulatedEngine;
use crate::support::TestResult;

const REPOSITORY: &str = "app";
const ENGINE_PROGRAM: &str = "docker";
const RUNNABLE: u32 = 0o755;
const SEARCH_PATH: &str = "PATH";
const ANSWERS_FILE: &str = "gate-answers.txt";
const REMOVAL_LIMIT: Duration = Duration::from_secs(30);
const REMOVAL_POLL: Duration = Duration::from_millis(20);

pub const NOTHING_LEFT: [&str; 0] = [];

pub fn quiet_server() -> FakeServer {
    FakeServer::with_queue(Vec::new())
}

pub struct GatedAgent {
    pub agent: ScriptedAgent,
    pub engine: SimulatedEngine,
    programs: TempDir,
}

impl GatedAgent {
    pub fn prepare() -> TestResult<Self> {
        let access = AgentAccess::ReadOnly;
        let agent =
            ScriptedAgent::in_repositories(&[REPOSITORY], &[], access)?;
        let engine = SimulatedEngine::new()?;
        let programs = TempDir::new()?;
        let program = programs.path().join(ENGINE_PROGRAM);
        fs::write(&program, engine.describe_program())?;
        fs::set_permissions(&program, Permissions::from_mode(RUNNABLE))?;

        let mut gated = Self {
            agent,
            engine,
            programs,
        };
        let program_folder = gated.programs.path().display();
        let search_path = format!("{program_folder}:{}", gated.search_path());
        gated.search_programs_in(&search_path);
        Ok(gated)
    }

    pub fn search_path(&self) -> &str {
        let sandboxes = &self.agent.scenario.configuration.sandboxes;
        &sandboxes[0].environment[SEARCH_PATH]
    }

    pub fn search_programs_in(&mut self, search_path: &str) {
        for sandbox in &mut self.agent.scenario.configuration.sandboxes {
            let environment = &mut sandbox.environment;
            environment.insert(SEARCH_PATH.to_owned(), search_path.to_owned());
        }
    }

    pub fn replace_engine(&self, script: &str) -> io::Result<()> {
        fs::write(self.programs.path().join(ENGINE_PROGRAM), script)
    }

    pub fn runner_data(&self) -> &Path {
        let configuration = &self.agent.scenario.configuration;
        &configuration.hidden_folders.runner_data
    }

    pub fn name_record(&self, name: &str) -> PathBuf {
        self.agent.scenario.folders.records.join(name)
    }

    pub fn visit(&mut self, visit: &str) {
        let answers = self.name_record(ANSWERS_FILE);
        self.agent.run_shell(&format!(
            "curl --silent --max-time 10 --output /dev/null \
             --write-out '%{{http_connect}} ' {visit} >> '{}'",
            answers.display()
        ));
    }

    pub fn read_answers(&self) -> io::Result<String> {
        fs::read_to_string(self.name_record(ANSWERS_FILE))
    }

    pub fn run_until_removed(
        &self,
        server: FakeServer,
    ) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
        self.agent.record_steps()?;
        let kept_count = self.count_items();
        let server = Arc::new(server);
        let scenario = &self.agent.scenario;
        let runtime = Runtime::new()?;
        runtime.block_on(async {
            let ending = execute_and_read_events(
                &server,
                &scenario.configuration,
                scenario.assignment.clone(),
            )
            .await;
            self.wait_until_left(kept_count).await;
            ending
        })
    }

    pub fn start_runner_until_left(
        &self,
        kept_count: usize,
    ) -> TestResult<()> {
        let server = Arc::new(quiet_server());
        let configuration = &self.agent.scenario.configuration;
        let shutdown = self.wait_until_left(kept_count);
        let runtime = Runtime::new()?;
        runtime.block_on(run_runner(server, configuration, shutdown))?;
        Ok(())
    }

    async fn wait_until_left(&self, kept_count: usize) {
        let latest_end = Instant::now() + REMOVAL_LIMIT;
        while self.count_items() > kept_count && Instant::now() < latest_end {
            sleep(REMOVAL_POLL).await;
        }
    }

    fn count_items(&self) -> usize {
        self.engine.list_items().map_or(0, |items| items.len())
    }

    pub fn list_names(&self) -> TestResult<Vec<String>> {
        let mut names = Vec::new();
        for item_path in self.engine.list_items()? {
            let name = item_path.file_name().ok_or("an item has no name")?;
            names.push(name.to_string_lossy().into_owned());
        }
        names.sort();
        Ok(names)
    }

    pub fn create_network(
        &self,
        network: &str,
        runner_data: &Path,
    ) -> TestResult<()> {
        let engine = ContainerEngine::Docker;
        let creations =
            describe_network_creations(engine, network, runner_data);
        let program = self.programs.path().join(&creations[0].program);
        let creating = Command::new(program)
            .args(&creations[0].arguments)
            .status()?;
        if !creating.success() {
            return Err("the engine created no network".into());
        }
        Ok(())
    }
}
