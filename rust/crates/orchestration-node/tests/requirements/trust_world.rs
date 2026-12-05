use crate::checked_links::{AttackerProbe, CheckedConnection, ImpostorProbe};
use crate::watched_runs::{WatchOutcome, WatchedRun};

#[derive(Debug)]
pub struct PairingAttempt {
    pub machine_name: String,
    pub outcome: Result<(), String>,
}

#[derive(Debug, Default)]
pub struct TrustState {
    pub checked_connection: Option<CheckedConnection>,
    pub impostor_probe: Option<ImpostorProbe>,
    pub attacker_probe: Option<AttackerProbe>,
    pub watched_run: Option<WatchedRun>,
    pub watch_outcome: Option<WatchOutcome>,
    pub plain_file_machine: Option<String>,
    pub pairing_attempt: Option<PairingAttempt>,
}

impl TrustState {
    pub fn watched_run(&self, title: &str) -> Result<&WatchedRun, String> {
        let watched = self.watched_run.as_ref();
        let matching = watched.filter(|run| run.title == title);
        matching.ok_or_else(|| format!("the task {title} does not run"))
    }
}
