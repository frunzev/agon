use std::fs;
use std::sync::Arc;

use orchestration_api::work::RunEvent;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::device::SandboxKind;
use orchestration_core::task::Task;
use orchestration_core::workspace::AgentAccess;
use orchestration_runner::agent_run_executor::AgentRunExecutor;
use orchestration_runner::branch_pusher::GitBranchPusher;
use orchestration_runner::run_executor::{RunExecutor, RunOutcome};
use orchestration_runner::runner_configuration::RunnerConfiguration;
use orchestration_runner::runner_server::RunnerServer;
use serde_json::{Value, json};
use tokio::runtime::Runtime;

use crate::assignments::{assignment_for, claude_task};
use crate::claude_runs::ClaudeScenario;
use crate::executor_support::RUN_NUMBER;
use crate::fake_agent::{
    FIXTURES, local_configuration, prepare_agent_folders,
};
use crate::fake_server::FakeServer;
use crate::git_support::{create_bare_origin, repository_at};
use crate::support::TestResult;

const SCRIPTED_TITLE: &str = "follow-the-steps";
const STEPS_FILE: &str = "steps.sh";
const ANSWERS_FILE: &str = "answers.txt";
const SEARCH_PATH: &str = "PATH";
const READ_PROMPT: &str = "IFS= read -r prompt_line";
const WAITING_REQUEST: &str = "wait-for-the-runner";

pub struct ScriptedAgent {
    pub scenario: ClaudeScenario,
    steps: Vec<String>,
}

impl ScriptedAgent {
    pub fn in_repositories(
        names: &[&str],
        files: &[(&str, &str)],
        agent_access: AgentAccess,
    ) -> TestResult<Self> {
        let folders = prepare_agent_folders()?;
        let mut repositories = Vec::new();
        for name in names {
            let root = folders.temporary.path();
            let origin = create_bare_origin(root, name, files)?;
            repositories.push(repository_at(&origin, agent_access));
        }
        let task = Task {
            agent_place: Some(AgentPlace::Container),
            ..claude_task(RUN_NUMBER, SCRIPTED_TITLE)
        };
        let assignment = assignment_for(task, None, repositories, RUN_NUMBER)?;
        let mut configuration = local_configuration(&folders, 1)?;
        for sandbox in &mut configuration.sandboxes {
            sandbox.kind = SandboxKind::Container;
        }
        Self::following_steps(ClaudeScenario {
            folders,
            configuration,
            assignment,
        })
    }

    pub fn following_steps(mut scenario: ClaudeScenario) -> TestResult<Self> {
        use_scripted_programs(&mut scenario.configuration)?;
        let task_folder = scenario.task_folder()?;
        let enter_folder = format!("cd '{}' || exit 1", task_folder.display());
        let mut agent = Self {
            scenario,
            steps: vec![enter_folder],
        };
        agent.print_line(&json!({
            "type": "system",
            "subtype": "init",
            "session_id": "session-scripted",
        }));
        Ok(agent)
    }

    pub fn read_prompt(&mut self) {
        self.run_shell(READ_PROMPT);
    }

    pub fn run_shell(&mut self, command: &str) {
        self.steps.push(command.to_owned());
    }

    pub fn print_line(&mut self, line: &Value) {
        let printing = format!("cat <<'END_OF_LINE'\n{line}\nEND_OF_LINE");
        self.run_shell(&printing);
    }

    pub fn write_file(&mut self, path: &str, content: &str) {
        let writing =
            format!("cat > '{path}' <<'END_OF_FILE'\n{content}END_OF_FILE");
        self.run_shell(&writing);
    }

    pub fn say(&mut self, text: &str) {
        self.print_line(&json!({
            "type": "assistant",
            "message": {"content": [{"type": "text", "text": text}]},
        }));
    }

    pub fn ask_and_record_answer(
        &mut self,
        request_id: &str,
        tool_name: &str,
        input: &Value,
    ) {
        self.print_line(&json!({
            "type": "control_request",
            "request_id": request_id,
            "request": {
                "subtype": "can_use_tool",
                "tool_name": tool_name,
                "input": input,
            },
        }));
        self.run_shell(&format!(
            "IFS= read -r answer && printf '%s\\n' \"$answer\" \
             >> \"$AGENT_RECORDS/{ANSWERS_FILE}\""
        ));
    }

    pub fn wait_for_the_runner(&mut self) {
        let input = json!({"command": "true"});
        self.ask_and_record_answer(WAITING_REQUEST, "Bash", &input);
    }

    pub fn finish(&mut self) {
        self.print_line(&json!({
            "type": "result",
            "subtype": "success",
            "is_error": false,
        }));
    }

    pub fn read_answers(&self) -> TestResult<Vec<Value>> {
        let answers_path = self.scenario.folders.records.join(ANSWERS_FILE);
        if !answers_path.exists() {
            return Ok(Vec::new());
        }
        let mut answers = Vec::new();
        for line in fs::read_to_string(answers_path)?.lines() {
            answers.push(serde_json::from_str(line)?);
        }
        Ok(answers)
    }

    pub fn record_steps(&self) -> TestResult<()> {
        let steps_path = self.scenario.folders.records.join(STEPS_FILE);
        let mut script = self.steps.join("\n");
        script.push('\n');
        fs::write(steps_path, script)?;
        Ok(())
    }

    pub fn run_on<S: RunnerServer>(
        &self,
        server: &Arc<S>,
    ) -> TestResult<RunOutcome> {
        self.record_steps()?;
        let executor = AgentRunExecutor::new(
            Arc::clone(server),
            GitBranchPusher,
            &self.scenario.configuration,
        )?;
        let assignment = self.scenario.assignment.clone();
        let runtime = Runtime::new()?;
        Ok(runtime.block_on(executor.execute(assignment)))
    }

    pub fn run_quietly(&self) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
        self.run_beside(&Arc::new(FakeServer::with_queue(Vec::new())))
    }

    pub fn run_beside(
        &self,
        server: &Arc<FakeServer>,
    ) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
        let outcome = self.run_on(server)?;
        let events = server.events_of(self.scenario.assignment.run.id);
        Ok((outcome, events))
    }
}

fn use_scripted_programs(
    configuration: &mut RunnerConfiguration,
) -> TestResult<()> {
    let system_path = std::env::var(SEARCH_PATH)?;
    let scripted_path = format!("{FIXTURES}/scripted_bin:{system_path}");
    for sandbox in &mut configuration.sandboxes {
        let environment = &mut sandbox.environment;
        environment.insert(SEARCH_PATH.to_owned(), scripted_path.clone());
    }
    Ok(())
}
