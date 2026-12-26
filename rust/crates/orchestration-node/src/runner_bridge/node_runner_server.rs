use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use orchestration_api::catalog::ImproveSkillRequest;
use orchestration_api::work::{
    ClaimResponse, ForgottenWork, HeartbeatRequest, RunEvent, RunEventsRequest,
};
use orchestration_core::identifiers::{
    AttachedFileId, RunId, SkillId, WorkspaceId,
};
use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_core::run::{ChatAuthor, ChatMessage};
use orchestration_core::run_lifecycle::is_run_stopped;
use orchestration_security::sealing::seal_text;
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender, unbounded_channel,
};

use super::file_readers::is_trusted_client;
use super::transient_retry::retry_transient;
use crate::content_sealing::{
    open_chat_message, open_run_assignment, seal_run_event,
};
use crate::node::Node;
use crate::node_error::NodeError;
use crate::peer_trust::find_devices_with_peer_key;
use crate::runner_bridge::watched_events::keep_watched_events;

type RunWorkspaces = BTreeMap<RunId, WorkspaceId>;
type LiveWatchers = Vec<UnboundedSender<LiveUpdate>>;

#[derive(Clone, Debug)]
pub(crate) struct LiveUpdate {
    pub(crate) run_id: RunId,
    pub(crate) events: Vec<RunEvent>,
}

#[derive(Debug)]
pub struct NodeRunnerServer {
    node: Arc<Node>,
    claimed_run_workspaces: Mutex<RunWorkspaces>,
    live_watchers: Mutex<LiveWatchers>,
}

impl NodeRunnerServer {
    #[must_use]
    pub fn new(node: Arc<Node>) -> Self {
        Self {
            node,
            claimed_run_workspaces: Mutex::new(RunWorkspaces::new()),
            live_watchers: Mutex::new(LiveWatchers::new()),
        }
    }

    pub(crate) fn subscribe_to_live_updates(
        &self,
    ) -> UnboundedReceiver<LiveUpdate> {
        let (watcher, updates) = unbounded_channel();
        self.lock_live_watchers().push(watcher);
        updates
    }

    pub(crate) async fn authorize_watcher(
        &self,
        run_id: RunId,
        watcher_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> Result<(), NodeError> {
        let workspace_id = self.find_claimed_workspace(run_id)?;
        let session = self.node.open_session()?;
        let devices = session.client().list_devices().await?;
        let claimants = find_devices_with_peer_key(&devices, watcher_key);
        let is_trusted_watcher = claimants
            .iter()
            .any(|claimant| is_trusted_client(claimant, workspace_id));
        if !is_trusted_watcher {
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
        let session = self.node.open_session()?;
        let agents = self.node.list_agents(&heartbeat.offers);
        tokio::spawn(refresh_known_logins(Arc::clone(&self.node)));
        let heartbeat = HeartbeatRequest {
            agents,
            ..heartbeat.clone()
        };
        let forgotten_work =
            session.client().send_heartbeat(&heartbeat).await?;
        self.node.refresh_server_group(&session).await?;
        Ok(forgotten_work)
    }

    pub(super) async fn claim(&self) -> Result<ClaimResponse, NodeError> {
        let session = self.node.open_session()?;
        let response = session.client().claim_run().await?;
        let Some(sealed_assignment) = response.assignment else {
            return Ok(ClaimResponse { assignment: None });
        };

        let assignment =
            open_run_assignment(&session.keyring, &sealed_assignment)?;
        let workspace_id = assignment.workspace_id;
        self.lock_workspaces()
            .insert(assignment.run.id, workspace_id);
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
        let session = self.node.open_session()?;
        let workspace_key = session.keyring.key_for(workspace_id)?;

        let mut sealed_events = Vec::new();
        for event in &events.events {
            sealed_events.push(seal_run_event(workspace_key, event)?);
        }
        let request = RunEventsRequest {
            events: sealed_events,
        };
        session.client().send_run_events(run_id, &request).await?;
        let watched_events = keep_watched_events(&events.events);
        if watched_events.is_empty() {
            return Ok(());
        }
        let update = LiveUpdate {
            run_id,
            events: watched_events,
        };
        self.lock_live_watchers()
            .retain(|watcher| watcher.send(update.clone()).is_ok());
        Ok(())
    }

    pub(super) async fn hand_over_sealed_improvement(
        &self,
        skill_id: SkillId,
        proposal: &ImproveSkillRequest,
    ) -> Result<(), NodeError> {
        let workspace_id = self.find_claimed_workspace(proposal.run_id)?;
        let session = self.node.open_session()?;
        let workspace_key = session.keyring.key_for(workspace_id)?;
        let sealed_proposal = ImproveSkillRequest {
            instructions: seal_text(workspace_key, &proposal.instructions)?,
            ..proposal.clone()
        };
        let client = session.client();
        client.improve_skill(skill_id, &sealed_proposal).await
    }

    pub(super) async fn read_opened_user_messages(
        &self,
        run_id: RunId,
    ) -> Result<Vec<ChatMessage>, NodeError> {
        let session = self.node.open_session()?;
        let run = session.client().read_run(run_id).await?;

        let mut user_messages = Vec::new();
        for message in &run.chat {
            if message.author == ChatAuthor::You {
                let opened = open_chat_message(&session.keyring, message)?;
                user_messages.push(opened);
            }
        }
        Ok(user_messages)
    }

    pub(super) async fn read_opened_file(
        &self,
        run_id: RunId,
        file_id: AttachedFileId,
    ) -> Result<Vec<u8>, NodeError> {
        let workspace_id = self.find_claimed_workspace(run_id)?;
        let session = self.node.open_session()?;
        let client = session.client();
        let sealed_contents = retry_transient(|| {
            client.read_attached_file(workspace_id, file_id)
        })
        .await?;
        let workspace_key = session.keyring.key_for(workspace_id)?;
        Ok(workspace_key.decrypt(&sealed_contents)?)
    }

    pub(super) async fn read_whether_stopped(
        &self,
        run_id: RunId,
    ) -> Result<bool, NodeError> {
        let session = self.node.open_session()?;
        let run = session.client().read_run(run_id).await?;
        Ok(is_run_stopped(run.status))
    }

    fn find_claimed_workspace(
        &self,
        run_id: RunId,
    ) -> Result<WorkspaceId, NodeError> {
        let workspaces = self.lock_workspaces();
        let workspace_id = workspaces.get(&run_id).copied();
        workspace_id.ok_or_else(|| NodeError::NotFound {
            kind: "claimed run",
            identifier: run_id.0.to_string(),
        })
    }

    fn lock_workspaces(&self) -> MutexGuard<'_, RunWorkspaces> {
        self.claimed_run_workspaces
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
    node.known_logins().refresh_when_stale().await;
}
