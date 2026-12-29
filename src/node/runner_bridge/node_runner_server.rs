use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimRequest, ClaimResponse, ForgottenWork, HeartbeatRequest, RunEvent,
    RunEventsRequest,
};
use orchestration_core::identifiers::{
    AttachedFileId, RunId, SkillId, WorkspaceId,
};
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_security::attached_file_ids::derive_attached_file_id;
use orchestration_security::sealing::{seal_name, seal_text};
use tokio::sync::mpsc::{Receiver, Sender, channel};

use super::chat_watching::may_watch_chat;
use super::claimed_runs::ClaimedRun;
use super::file_readers::is_trusted_client;
use super::login_logging::log_unread_logins;
use super::sealed_heartbeat::send_sealed_heartbeat;
use super::transient_retry::retry_in_new_sessions;
use super::unreadable_steps::describe_unreadable_step;
use crate::content_sealing::{open_run_assignment, seal_run_event};
use crate::node::Node;
use crate::node_error::NodeError;
use crate::peer_trust::find_devices_with_peer_key;
use crate::runner_bridge::watched_events::keep_watched_events;

type ClaimedRuns = BTreeMap<RunId, ClaimedRun>;
type LiveWatchers = Option<Vec<LiveWatcher>>;

const WAITING_UPDATE_LIMIT: usize = 64;

#[derive(Debug)]
struct LiveWatcher {
    run_id: RunId,
    updates: Sender<Vec<RunEvent>>,
}

impl LiveWatcher {
    fn keeps_up(&self, run_id: RunId, events: &[RunEvent]) -> bool {
        if self.run_id != run_id {
            return !self.updates.is_closed();
        }
        self.updates.try_send(events.to_vec()).is_ok()
    }
}

#[derive(Debug)]
pub struct NodeRunnerServer {
    node: Arc<Node>,
    claimed_runs: Mutex<ClaimedRuns>,
    live_watchers: Mutex<LiveWatchers>,
}

impl NodeRunnerServer {
    #[must_use]
    pub fn new(node: Arc<Node>) -> Self {
        Self {
            node,
            claimed_runs: Mutex::new(ClaimedRuns::new()),
            live_watchers: Mutex::new(Some(Vec::new())),
        }
    }

    pub(crate) fn subscribe_to_live_updates(
        &self,
        run_id: RunId,
    ) -> Receiver<Vec<RunEvent>> {
        let (updates, waiting_updates) = channel(WAITING_UPDATE_LIMIT);
        if let Some(watchers) = self.lock_live_watchers().as_mut() {
            watchers.push(LiveWatcher { run_id, updates });
        }
        waiting_updates
    }

    pub(super) fn dismiss_live_watchers(&self) {
        *self.lock_live_watchers() = None;
    }

    pub(crate) async fn authorize_watcher(
        &self,
        run_id: RunId,
        watcher_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> Result<(), NodeError> {
        let claimed_run = self.find_claimed_run(run_id)?;
        let asked = self.node.ask_with_current_keys(|session| async move {
            let devices = session.list_devices().await?;
            Ok((session, devices))
        });
        let (session, devices) = asked.await?;
        let mut watchers = find_devices_with_peer_key(&devices, watcher_key);
        watchers.retain(|watcher| {
            is_trusted_client(watcher, claimed_run.workspace_id)
        });
        if let Some(starter_id) = &claimed_run.chat_starter {
            let account_devices =
                session.client().list_unproven_devices().await?;
            watchers.retain(|watcher| {
                may_watch_chat(&account_devices, starter_id, &watcher.id)
            });
        }

        if watchers.is_empty() {
            return Err(NodeError::UntrustedPeer);
        }
        Ok(())
    }

    pub(crate) fn node(&self) -> &Node {
        &self.node
    }

    pub(super) async fn announce(
        &self,
        heartbeat: &HeartbeatRequest,
    ) -> Result<ForgottenWork, NodeError> {
        let agents = self.node.list_agents(&heartbeat.offers);
        tokio::spawn(refresh_known_logins(Arc::clone(&self.node)));
        let heartbeat = &HeartbeatRequest {
            agents,
            ..heartbeat.clone()
        };
        let asked = self.node.ask_with_current_keys(|session| async move {
            let work = send_sealed_heartbeat(&session, heartbeat).await?;
            Ok((session, work))
        });
        let (session, forgotten_work) = asked.await?;
        self.node.refresh_server_group(&session).await?;
        let highest_term = self.node.device_files().load_highest_term()?;
        if forgotten_work.term_number < highest_term {
            return Ok(ForgottenWork::default());
        }
        Ok(forgotten_work)
    }

    pub(super) async fn claim(
        &self,
        request: &ClaimRequest,
    ) -> Result<ClaimResponse, NodeError> {
        let asked = self.node.ask_with_current_keys(|session| async move {
            session.client().claim_run(request).await
        });
        let Some(sealed_assignment) = asked.await?.assignment else {
            return Ok(ClaimResponse { assignment: None });
        };

        let session = self.node.open_session()?;
        let opening =
            open_run_assignment(&session.keyring, &sealed_assignment);
        if let Err(problem) = &opening {
            let run_id = sealed_assignment.run.id;
            let report = describe_unreadable_step(&sealed_assignment, problem);
            session.client().send_run_events(run_id, &report).await?;
        }
        let assignment = opening?;

        self.lock_claimed_runs()
            .entry(assignment.run.id)
            .or_insert_with(|| ClaimedRun::new(&assignment))
            .note_stored_addresses(&sealed_assignment, &assignment);
        Ok(ClaimResponse {
            assignment: Some(assignment),
        })
    }

    pub(super) async fn post_sealed(
        &self,
        run_id: RunId,
        events: &RunEventsRequest,
    ) -> Result<(), NodeError> {
        let workspace_id = self.find_claimed_workspace(run_id)?;
        let sending = self.node.ask_with_current_keys(|session| async move {
            let workspace_key = session.keyring.key_for(workspace_id)?;
            let mut sealed_events = Vec::new();
            for event in &events.events {
                sealed_events.push(seal_run_event(workspace_key, event)?);
            }
            let request = RunEventsRequest {
                batch_id: events.batch_id,
                events: sealed_events,
            };
            session.client().send_run_events(run_id, &request).await
        });
        sending.await?;
        let watched_events = keep_watched_events(&events.events);
        if watched_events.is_empty() {
            return Ok(());
        }
        if let Some(watchers) = self.lock_live_watchers().as_mut() {
            watchers
                .retain(|watcher| watcher.keeps_up(run_id, &watched_events));
        }
        Ok(())
    }

    pub(super) async fn hand_over_sealed_improvement(
        &self,
        skill_id: SkillId,
        proposal: &ImproveSkillRequest,
    ) -> Result<(), NodeError> {
        let workspace_id = self.find_claimed_workspace(proposal.run_id)?;
        let sending = self.node.ask_with_current_keys(|session| async move {
            let workspace_key = session.keyring.key_for(workspace_id)?;
            let instructions = &proposal.instructions;
            let sealed_proposal = ImproveSkillRequest {
                instructions: seal_text(workspace_key, instructions)?,
                summary: seal_name(&[workspace_key], &proposal.summary)?,
                ..proposal.clone()
            };
            let client = session.client();
            client.improve_skill(skill_id, &sealed_proposal).await
        });
        sending.await
    }

    pub(super) async fn read_opened_file(
        &self,
        run_id: RunId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, NodeError> {
        let workspace_id = self.find_claimed_workspace(run_id)?;
        retry_in_new_sessions(&self.node, |session| async move {
            let client = session.client();
            let sealed_contents =
                client.read_attached_file(workspace_id, file_id).await?;
            let chain = session.keyring.chain_for(workspace_id)?;
            Ok(chain.decrypt(&sealed_contents)?)
        })
        .await
    }

    pub(super) async fn save_sealed_file(
        &self,
        run_id: RunId,
        contents: &[u8],
    ) -> Result<AttachedFileId, NodeError> {
        let workspace_id = self.find_claimed_workspace(run_id)?;
        let first_session = self.node.open_session()?;
        let first_key = first_session.keyring.key_for(workspace_id)?;
        let sealed_first = &first_key.encrypt(contents)?;
        retry_in_new_sessions(&self.node, |session| async move {
            let workspace_key = session.keyring.key_for(workspace_id)?;
            let sealed_contents = match workspace_key.decrypt(sealed_first) {
                Ok(_) => sealed_first.clone(),
                Err(_changed_key) => workspace_key.encrypt(contents)?,
            };
            let file_id = derive_attached_file_id(&sealed_contents);
            let client = session.client();
            client
                .save_attached_file(workspace_id, file_id, sealed_contents)
                .await?;
            Ok(file_id)
        })
        .await
    }

    pub(super) fn find_claimed_workspace(
        &self,
        run_id: RunId,
    ) -> Result<WorkspaceId, NodeError> {
        self.find_claimed_run(run_id).map(|run| run.workspace_id)
    }

    pub(super) fn find_claimed_run(
        &self,
        run_id: RunId,
    ) -> Result<ClaimedRun, NodeError> {
        let claimed_run = self.lock_claimed_runs().get(&run_id).cloned();
        claimed_run.ok_or_else(|| NodeError::NotFound {
            kind: "claimed run",
            identifier: run_id.0.to_string(),
        })
    }

    fn lock_claimed_runs(&self) -> MutexGuard<'_, ClaimedRuns> {
        self.claimed_runs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_live_watchers(&self) -> MutexGuard<'_, LiveWatchers> {
        self.live_watchers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

async fn refresh_known_logins(node: Arc<Node>) {
    if let Err(problem) = node.known_logins().refresh_when_stale().await {
        log_unread_logins(&problem);
    }
}
