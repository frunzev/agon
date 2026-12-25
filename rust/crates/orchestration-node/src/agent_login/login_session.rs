use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::thread;

use orchestration_core::agent_place::AgentPlace;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::interactive_terminal::{
    TerminalKeyboard, TerminalProcess, TerminalStopper,
    start_interactive_terminal,
};
use orchestration_hub::process_supervisor::{ProcessExit, SupervisorError};
use serde::Serialize;
use tokio::sync::mpsc::Receiver;

use super::gemini_login_ending::stop_once_logged_in;
use super::login_outcome::{LoginOutcome, decide_login_outcome};
use super::login_progress::{
    LOGIN_TERMINAL_SIZE, LoginEnding, LoginProgress, lock_progress,
};
use super::login_states::has_gemini_login_file;
use super::login_words::{LoginWords, choose_login_words};
use super::long_lived_tokens::hide_long_lived_tokens;
use crate::agent_credentials::AgentCredentials;
use crate::node_error::NodeError;

const WAITING_OUTPUT_LIMIT: usize = 64 * 1024;
const WORD_SEPARATOR: &str = " ";
const STOPPED_PROBLEM: &str = "the login was stopped";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoginState {
    Running,
    Finished,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AgentLoginView {
    pub agent: AgentKind,
    pub place: AgentPlace,
    pub command: String,
    pub lines: Vec<String>,
    pub state: LoginState,
    pub problem: Option<String>,
}

#[derive(Debug)]
struct LoginFollower {
    agent: AgentKind,
    place: AgentPlace,
    progress: Arc<Mutex<LoginProgress>>,
    credentials: Arc<AgentCredentials>,
}

#[derive(Debug)]
pub(crate) struct LoginSession {
    agent: AgentKind,
    place: AgentPlace,
    words: LoginWords,
    keyboard: TerminalKeyboard,
    stopper: TerminalStopper,
    progress: Arc<Mutex<LoginProgress>>,
}

impl LoginSession {
    pub(crate) fn start(
        agent: AgentKind,
        place: AgentPlace,
        credentials: Arc<AgentCredentials>,
    ) -> Result<Self, NodeError> {
        let words = choose_login_words(agent, place)?;
        let terminal = start_interactive_terminal(
            &describe_login_command(words),
            LOGIN_TERMINAL_SIZE,
            WAITING_OUTPUT_LIMIT,
        )?;
        let progress = Arc::new(Mutex::new(LoginProgress::default()));
        let follower = LoginFollower {
            agent,
            place,
            progress: Arc::clone(&progress),
            credentials,
        };
        let output = terminal.output;
        let process = terminal.process;
        thread::spawn(move || follower.follow(output, process));
        if agent == AgentKind::GeminiCli {
            let stopper = terminal.stopper.clone();
            let watched_progress = Arc::clone(&progress);
            thread::spawn(move || {
                stop_once_logged_in(stopper, &watched_progress);
            });
        }
        Ok(Self {
            agent,
            place,
            words,
            keyboard: terminal.keyboard,
            stopper: terminal.stopper,
            progress,
        })
    }

    pub(crate) fn has_ended(&self) -> bool {
        lock_progress(&self.progress).ending.is_some()
    }

    pub(crate) fn view(&self) -> AgentLoginView {
        let progress = lock_progress(&self.progress);
        let lines = progress
            .screen
            .lines()
            .iter()
            .map(|line| hide_long_lived_tokens(line))
            .collect();
        let (state, problem) = match &progress.ending {
            None => (LoginState::Running, None),
            Some(LoginEnding::Finished) => (LoginState::Finished, None),
            Some(LoginEnding::Failed(problem)) => {
                (LoginState::Failed, Some(problem.clone()))
            }
        };
        AgentLoginView {
            agent: self.agent,
            place: self.place,
            command: self.words.join(WORD_SEPARATOR),
            lines,
            state,
            problem,
        }
    }

    pub(crate) fn type_keys(&mut self, keys: &str) -> Result<(), NodeError> {
        Ok(self.keyboard.send_keys(keys)?)
    }

    pub(crate) fn stop(&mut self) -> Result<(), NodeError> {
        let mut progress = lock_progress(&self.progress);
        if progress.has_exited {
            return Ok(());
        }
        progress.is_stop_requested = true;
        drop(progress);

        let stopped = self.stopper.stop();
        let has_exited_meanwhile = lock_progress(&self.progress).has_exited;
        match stopped {
            Err(problem) if !has_exited_meanwhile => Err(problem.into()),
            _ => Ok(()),
        }
    }
}

impl From<SupervisorError> for NodeError {
    fn from(problem: SupervisorError) -> Self {
        Self::LoginTerminal(problem.to_string())
    }
}

impl LoginFollower {
    fn follow(
        self,
        mut output: Receiver<String>,
        mut process: TerminalProcess,
    ) {
        while let Some(text) = output.blocking_recv() {
            lock_progress(&self.progress).take_output(&text);
        }
        let exit = process.wait_for_exit();
        let (seen_token, is_stop_requested) = {
            let mut progress = lock_progress(&self.progress);
            progress.has_exited = true;
            (progress.seen_token.clone(), progress.is_stop_requested)
        };
        let is_in_gemini =
            self.agent == AgentKind::GeminiCli && has_gemini_login_file();
        let ending = match exit {
            _ if is_in_gemini => LoginEnding::Finished,
            Ok(ProcessExit::KilledBySignal(_)) if is_stop_requested => {
                LoginEnding::Failed(STOPPED_PROBLEM.to_owned())
            }
            Ok(exit) => {
                let token = seen_token.as_deref().map(String::as_str);
                let outcome =
                    decide_login_outcome(self.agent, self.place, &exit, token);
                self.settle(outcome)
            }
            Err(problem) => LoginEnding::Failed(problem.to_string()),
        };
        lock_progress(&self.progress).ending = Some(ending);
    }

    fn settle(&self, outcome: LoginOutcome) -> LoginEnding {
        match outcome {
            LoginOutcome::LoggedIn => LoginEnding::Finished,
            LoginOutcome::Connected(credential) => {
                match self.credentials.keep(credential) {
                    Ok(()) => LoginEnding::Finished,
                    Err(problem) => LoginEnding::Failed(problem.to_string()),
                }
            }
            LoginOutcome::Failed(problem) => LoginEnding::Failed(problem),
        }
    }
}

fn describe_login_command(words: LoginWords) -> CommandSpecification {
    let arguments = words[1..].iter().map(ToString::to_string).collect();
    CommandSpecification {
        program: words[0].to_owned(),
        arguments,
        environment: BTreeMap::new(),
        working_directory: None,
    }
}
