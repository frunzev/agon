use std::collections::BTreeMap;
use std::mem::take;
use std::sync::Arc;
use std::time::{Duration, Instant};

use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use tokio::time::sleep;

use super::keeper_signals::is_refusal;
use crate::devices::features::keep_backup::{
    ProbeAnswer, REPLICA_WAIT, pause_after_copy,
};
use crate::devices::shared::{
    JoinServerGroupRequest, NodeError, PeerAddress, PeerDialer, ServerAddress,
    ServerClient, ServerGroup, ServerGroupView, ServerMember, TrustRecord,
    approve_revocation, keep_proven_group, may_follow_term,
};

const REPLICA_ANSWER_MARGIN: Duration = Duration::from_secs(5);
const UNKNOWN_SERVER_KIND: &str = "app server";

type CachedClient = (PeerAddress, ServerClient);

#[derive(Debug, Default)]
pub(super) struct MemberAnswers {
    pub(super) probes: Vec<ProbeAnswer>,
    pub(super) is_refused: bool,
}

#[derive(Debug)]
pub(super) struct MemberLinks {
    identity: Arc<DeviceIdentity>,
    dialer: Arc<PeerDialer>,
    addresses: BTreeMap<DeviceId, PeerAddress>,
    clients: BTreeMap<DeviceId, CachedClient>,
    copy_pause: Duration,
}

impl MemberLinks {
    pub(super) fn new(
        identity: Arc<DeviceIdentity>,
        dialer: Arc<PeerDialer>,
    ) -> Self {
        Self {
            identity,
            dialer,
            addresses: BTreeMap::new(),
            clients: BTreeMap::new(),
            copy_pause: Duration::ZERO,
        }
    }

    pub(super) fn remember_addresses(&mut self, group: &ServerGroup) {
        for member in &group.members {
            let server_id = member.membership.server_id.clone();
            self.addresses.insert(server_id, member.address.clone());
        }
    }

    pub(super) async fn probe_members(
        &mut self,
        group: &ServerGroup,
        own_server_id: &DeviceId,
        record: &TrustRecord,
    ) -> MemberAnswers {
        let mut answers = MemberAnswers::default();
        for member in &group.members {
            let server_id = &member.membership.server_id;
            if server_id == own_server_id {
                continue;
            }
            let view = match self.probe(server_id).await {
                Ok(view) => view,
                Err(problem) => {
                    answers.is_refused |= is_refusal(&problem);
                    continue;
                }
            };
            if let Ok(proven) = keep_proven_group(record, view.group)
                && may_follow_term(group.term_number(), proven.term_number())
            {
                self.remember_addresses(&proven);
                answers.probes.push(ProbeAnswer {
                    server_id: server_id.clone(),
                    term: proven.term,
                    standing: view.standing,
                });
            }
        }
        answers
    }

    pub(super) async fn fetch_replica(
        &mut self,
        server_id: &DeviceId,
        after_revision: u64,
    ) -> Result<Option<Vec<u8>>, NodeError> {
        sleep(take(&mut self.copy_pause)).await;
        let client = self.client_for(server_id)?;
        let longest_wait = REPLICA_WAIT + REPLICA_ANSWER_MARGIN;
        let asked_at = Instant::now();
        let replica = client
            .signed(&self.identity)
            .fetch_replica(after_revision, longest_wait)
            .await?;
        self.copy_pause = pause_after_copy(asked_at.elapsed(), REPLICA_WAIT);
        Ok(replica)
    }

    pub(super) async fn send_own_member(
        &mut self,
        server_id: &DeviceId,
        member: ServerMember,
    ) -> Result<(), NodeError> {
        let client = self.client_for(server_id)?;
        let request = JoinServerGroupRequest { member };
        client
            .signed(&self.identity)
            .join_server_group(&request)
            .await?;
        Ok(())
    }

    pub(super) async fn revoke_device(
        &mut self,
        server_id: &DeviceId,
        device_id: &DeviceId,
        record: &TrustRecord,
    ) -> Result<(), NodeError> {
        let client = self.client_for(server_id)?;
        let kept_devices = record.list_kept_devices(device_id);
        let request =
            approve_revocation(&self.identity, device_id, kept_devices);
        client
            .signed(&self.identity)
            .revoke_device(device_id, &request)
            .await
    }

    async fn probe(
        &mut self,
        server_id: &DeviceId,
    ) -> Result<ServerGroupView, NodeError> {
        let client = self.client_for(server_id)?;
        client.signed(&self.identity).probe_server_group().await
    }

    pub(super) fn client_for(
        &mut self,
        server_id: &DeviceId,
    ) -> Result<ServerClient, NodeError> {
        let address =
            self.addresses.get(server_id).cloned().ok_or_else(|| {
                NodeError::NotFound {
                    kind: UNKNOWN_SERVER_KIND,
                    identifier: server_id.0.clone(),
                }
            })?;
        if let Some((known_address, client)) = self.clients.get(server_id)
            && *known_address == address
        {
            return Ok(client.clone());
        }
        let server_address = ServerAddress::Peer(address.clone());
        let client = ServerClient::connect(&server_address, &self.dialer)?;
        self.clients
            .insert(server_id.clone(), (address, client.clone()));
        Ok(client)
    }
}
