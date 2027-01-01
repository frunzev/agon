use std::fs;
use std::path::{Path, PathBuf};

use agon_modules::projects::AgentAccess;
use agon_modules::tasks::{RunEvent, RunOutcome};

use crate::support::runner::event_queries::log_texts;
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::TestResult;

pub const REPOSITORY: &str = "app";
pub const OPEN_FILE: &str = "app.txt";
pub const OPEN_TEXT: &str = "first\n";
pub const HIDDEN_NAME: &str = ".env";
pub const LEFT_OUT: &str = "in the sandbox: ";
const OUTPUT_FILE: &str = "output.txt";

pub struct ReturnDesk {
    pub agent: ScriptedAgent,
    pub worktree: PathBuf,
}

pub struct StepEnd {
    pub outcome: RunOutcome,
    pub events: Vec<RunEvent>,
    pub output: String,
}

impl ReturnDesk {
    pub fn new(files: &[(&str, &str)]) -> TestResult<Self> {
        let access = AgentAccess::ReadOnly;
        let mut agent =
            ScriptedAgent::in_repositories(&[REPOSITORY], files, access)?;
        let protected_files = &mut agent.scenario.assignment.protected_files;
        protected_files.patterns =
            vec![HIDDEN_NAME.to_owned(), format!("{HIDDEN_NAME}.*")];
        let worktree = agent.scenario.worktree()?;
        Ok(Self { agent, worktree })
    }

    pub fn begin(&mut self) {
        self.agent.start_over();
        self.agent.read_prompt();
    }

    pub fn work(&mut self, script: &str) {
        self.agent.run_shell(&format!(
            "(\ncd {REPOSITORY} || exit 1\n{script}\n) \
             >> \"$AGENT_RECORDS/{OUTPUT_FILE}\" 2>&1"
        ));
    }

    pub fn end(&mut self) -> TestResult<StepEnd> {
        self.agent.finish();
        let output = self.agent.scenario.folders.records.join(OUTPUT_FILE);
        fs::write(&output, "")?;
        let (outcome, events) = self.agent.run_quietly()?;
        let output = fs::read(output)?;
        Ok(StepEnd {
            outcome,
            events,
            output: String::from_utf8_lossy(&output).into_owned(),
        })
    }

    pub fn run_step(&mut self, script: &str) -> TestResult<StepEnd> {
        self.begin();
        self.work(script);
        self.end()
    }

    pub fn read(&self, path: &str) -> Option<String> {
        let contents = fs::read(self.worktree.join(path)).ok()?;
        Some(String::from_utf8_lossy(&contents).into_owned())
    }

    pub fn write(&self, path: &str, text: &str) -> TestResult<()> {
        write_into(&self.worktree, path, text)
    }
}

impl StepEnd {
    pub fn names_left_out(&self, part: &str) -> bool {
        let notes = log_texts(&self.events);
        notes
            .iter()
            .any(|note| note.contains(part) && note.contains(LEFT_OUT))
    }

    pub fn describe(&self) -> String {
        let notes = log_texts(&self.events);
        format!("{:?}\n{}\n{notes:#?}", self.outcome, self.output)
    }
}

pub fn write_into(folder: &Path, path: &str, text: &str) -> TestResult<()> {
    let file = folder.join(path);
    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(file, text)?;
    Ok(())
}
