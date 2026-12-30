use std::io::Read;
use std::net::TcpListener;
use std::path::Path;
use std::thread;

use tokio::sync::mpsc::{UnboundedReceiver, unbounded_channel};

use crate::support::runner::git_support::run_git;
use crate::support::runner::support::TestResult;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SilentPart {
    EveryAnswer,
    Pushes,
}

impl SilentPart {
    fn name_address_setting(self) -> &'static str {
        match self {
            Self::EveryAnswer => "remote.origin.url",
            Self::Pushes => "remote.origin.pushurl",
        }
    }
}

pub struct SilentGitServer {
    address: String,
    pub accepted: UnboundedReceiver<()>,
    pub ended: UnboundedReceiver<()>,
}

impl SilentGitServer {
    pub fn start() -> TestResult<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let address = format!("http://{}/app.git", listener.local_addr()?);
        let (accepted_sender, accepted) = unbounded_channel();
        let (ended_sender, ended) = unbounded_channel();
        thread::spawn(move || {
            while let Ok((mut connection, _)) = listener.accept() {
                if accepted_sender.send(()).is_err() {
                    return;
                }
                let _connection_ending =
                    connection.read_to_end(&mut Vec::new());
                if ended_sender.send(()).is_err() {
                    return;
                }
            }
        });
        Ok(Self {
            address,
            accepted,
            ended,
        })
    }

    pub fn become_origin_of(&self, repository: &Path) -> TestResult<()> {
        self.take_over(repository, SilentPart::EveryAnswer)
    }

    pub fn take_over(
        &self,
        repository: &Path,
        silent_part: SilentPart,
    ) -> TestResult<()> {
        run_git(repository, &["config", "http.proxy", ""])?;
        let setting = silent_part.name_address_setting();
        run_git(repository, &["config", setting, &self.address])?;
        Ok(())
    }
}
