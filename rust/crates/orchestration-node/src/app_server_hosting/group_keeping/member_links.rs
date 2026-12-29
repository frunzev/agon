use std::collections::BTreeMap;
use std::mem::take;
use std::sync::Arc;
use std::time::{Duration, Instant};

use orchestration_api::server_group::{
    JoinServerGroupRequest, ServerGroupView,
};
use orchestration_core::copy_rhythm::pause_after_copy;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::server_group::{ServerGroup, ServerMember};
use orchestration_core::server_keeping::ProbeAnswer;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::trust_record::TrustRecord;
use orchestration_server::REPLICA_WAIT;
use tokio::time::{sleep, timeout};

use crate::device_trust::{approve_revocation, keep_proven_group};
use crate::node_error::NodeError;
use crate::server_address::ServerAddress;
use crate::server_client::{PeerDialer, ServerClient};

pub(super) const PROBE_LIMIT: Duration = Duration::from_secs(3);
const PROBE_RETRY_PAUSE: Duration = Duration::from_millis(200);
const REPLICA_ANSWER_MARGIN: Duration = Duration::from_secs(5);
const LATE_PROBE: &str = "the app server did not answer the probe in time";
const UNKNOWN_SERVER_KIND: &str = "app server";

type CachedClient = (PeerAddress, ServerClient);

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
    ) -> Vec<ProbeAnswer> {
        let mut answers = Vec::new();
        for member in &group.members {
            let server_id = &member.membership.server_id;
            if server_id == own_server_id {
                continue;
            }
            if let Ok(view) = self.probe(server_id).await
                && let Ok(group) = keep_proven_group(record, view.group)
            {
                self.remember_addresses(&group);
                answers.push(ProbeAnswer {
                    server_id: server_id.clone(),
                    term: group.term,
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
    ) -> Result<(), NodeError> {
        let client = self.client_for(server_id)?;
        let request = approve_revocation(&self.identity, device_id);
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
        let signed = client.signed(&self.identity);
        // A link that broke says nothing about who leads, so ask once more.
        let asking = async {
            loop {
                let answer = signed.read_server_group().await;
                if !matches!(answer, Err(NodeError::ServerUnreachable(_))) {
                    return answer;
                }
                sleep(PROBE_RETRY_PAUSE).await;
            }
        };
        timeout(PROBE_LIMIT, asking).await.unwrap_or_else(|_| {
            Err(NodeError::ServerUnreachable(LATE_PROBE.to_owned()))
        })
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
