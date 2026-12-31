use std::sync::{Arc, Mutex};
use std::thread;

use serde::Serialize;
use tokio::sync::mpsc::Receiver;

use super::agent_programs::AgentEnvironment;
use super::gemini_login_ending::stop_once_logged_in;
use super::login_container::LoginContainer;
use super::login_logging::log_unsettled_login;
use super::login_outcome::{LoginOutcome, decide_login_outcome};
use super::login_progress::{
    LOGIN_TERMINAL_SIZE, LoginEnding, LoginProgress, lock_progress,
};
use super::login_states::has_gemini_login_file;
use super::login_target::LoginTarget;
use super::login_words::{LoginWords, choose_login_words};
use super::long_lived_tokens::hide_long_lived_tokens;
use agon_shared::processes::{
    CommandSpecification, ProcessExit, SupervisorError, TerminalKeyboard,
    TerminalProcess, TerminalStopper, start_interactive_terminal,
};

use crate::devices::NodeError;

use crate::agents::shared::{AgentKind, AgentPlace, ExtraSubscriptionNumber};

const WAITING_OUTPUT_LIMIT: usize = 64 * 1024;
const WORD_SEPARATOR: &str = " ";
const STOPPED_PROBLEM: &str = "the login was stopped";
const NO_PLACE_PROBLEM: &str = "the login has no place to be kept";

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subscription: Option<ExtraSubscriptionNumber>,
    pub place: AgentPlace,
    pub command: String,
    pub lines: Vec<String>,
    pub state: LoginState,
    pub problem: Option<String>,
}

#[derive(Debug)]
struct LoginFollower {
    target: LoginTarget,
    progress: Arc<Mutex<LoginProgress>>,
    container: Option<LoginContainer>,
}

#[derive(Debug)]
pub struct LoginSession {
    target: LoginTarget,
    words: LoginWords,
    keyboard: TerminalKeyboard,
    stopper: TerminalStopper,
    progress: Arc<Mutex<LoginProgress>>,
}

impl LoginSession {
    pub(crate) fn start(
        target: LoginTarget,
        container: Option<LoginContainer>,
    ) -> Result<Self, NodeError> {
        let words = choose_login_words(target.agent, target.place)?;
        let command = match &container {
            Some(container) => container.describe_login(words),
            None => describe_login_command(words, &target.environment),
        };
        let terminal = start_interactive_terminal(
            &command,
            LOGIN_TERMINAL_SIZE,
            WAITING_OUTPUT_LIMIT,
        )?;
        let progress = Arc::new(Mutex::new(LoginProgress::default()));
        let follower = LoginFollower {
            target: target.clone(),
            progress: Arc::clone(&progress),
            container,
        };
        let output = terminal.output;
        let process = terminal.process;
        thread::spawn(move || follower.follow(output, process));
        if target.agent == AgentKind::GeminiCli {
            let environment = target.environment.clone();
            let stopper = terminal.stopper.clone();
            let watched_progress = Arc::clone(&progress);
            thread::spawn(move || {
                stop_once_logged_in(stopper, &watched_progress, &environment);
            });
        }
        Ok(Self {
            target,
            words,
            keyboard: terminal.keyboard,
            stopper: terminal.stopper,
            progress,
        })
    }

    pub(crate) fn has_ended(&self) -> bool {
        lock_progress(&self.progress).ending.is_some()
    }

    pub(crate) fn is_stop_requested(&self) -> bool {
        lock_progress(&self.progress).is_stop_requested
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
            agent: self.target.agent,
            subscription: self.target.subscription,
            place: self.target.place,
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
        progress.is_stop_requested = true;
        if progress.has_exited {
            return Ok(());
        }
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
        let agent = self.target.agent;
        let is_in_gemini = agent == AgentKind::GeminiCli
            && has_gemini_login_file(&self.target.environment);
        let ending = match exit {
            _ if is_in_gemini => LoginEnding::Finished,
            Ok(ProcessExit::KilledBySignal(_)) if is_stop_requested => {
                LoginEnding::Failed(STOPPED_PROBLEM.to_owned())
            }
            Ok(exit) => {
                let token = seen_token.as_deref().map(String::as_str);
                let outcome = decide_login_outcome(
                    agent,
                    self.target.place,
                    &exit,
                    token,
                );
                self.settle(outcome)
            }
            Err(problem) => LoginEnding::Failed(problem.to_string()),
        };
        let ending = self.settle_subscription(ending);
        lock_progress(&self.progress).ending = Some(ending);
    }

    fn settle_subscription(&self, ending: LoginEnding) -> LoginEnding {
        let settled = match ending {
            LoginEnding::Finished => self.target.keep_folder(),
            LoginEnding::Failed(_) => self.target.discard_folder(),
        };
        let Err(problem) = settled else {
            return ending;
        };
        log_unsettled_login(&problem);
        match ending {
            LoginEnding::Finished => LoginEnding::Failed(problem.to_string()),
            LoginEnding::Failed(_) => ending,
        }
    }

    fn settle(&self, outcome: LoginOutcome) -> LoginEnding {
        if let Some(container) = &self.container {
            let kept = container.keep(self.target.owner(), outcome);
            return kept.map_or_else(LoginEnding::Failed, |()| {
                LoginEnding::Finished
            });
        }
        match outcome {
            LoginOutcome::LoggedIn => LoginEnding::Finished,
            LoginOutcome::Connected(_) => {
                LoginEnding::Failed(NO_PLACE_PROBLEM.to_owned())
            }
            LoginOutcome::Failed(problem) => LoginEnding::Failed(problem),
        }
    }
}

fn describe_login_command(
    words: LoginWords,
    environment: &AgentEnvironment,
) -> CommandSpecification {
    let arguments = words[1..].iter().map(ToString::to_string).collect();
    CommandSpecification {
        program: words[0].to_owned(),
        arguments,
        environment: environment.clone(),
        working_directory: None,
    }
}
