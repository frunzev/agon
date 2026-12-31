use std::sync::Arc;
use std::time::Duration;

use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use tokio::task::JoinSet;
use tokio::time::sleep;

use crate::devices::shared::{
    Device, Node, NodeError, SERVERS_NOT_COMPARED, ServerAddress,
    ServerClient, ServerGroupView, TrustRecord, choose_newer_group,
    log_link_failure,
};

const COMPARING_PAUSE: Duration = Duration::from_secs(60);

pub async fn keep_comparing_server_groups(node: Arc<Node>) {
    node.settle_server_group().await;
    loop {
        sleep(COMPARING_PAUSE).await;
        node.follow_newer_group().await;
    }
}

impl Node {
    pub async fn settle_server_group(&self) {
        self.first_group_comparison
            .get_or_init(|| self.follow_newer_group())
            .await;
    }

    async fn follow_newer_group(&self) {
        match self.compare_server_groups().await {
            Ok(()) | Err(NodeError::NoAccount | NodeError::NoAppServer) => {}
            Err(problem) => log_link_failure(SERVERS_NOT_COMPARED, &problem),
        }
    }

    async fn compare_server_groups(&self) -> Result<(), NodeError> {
        let session = self.open_session()?;
        let known = Arc::new(self.trusted_devices.read()?);
        let mut servers = session.server.split_by_server();
        servers.extend(self.connect_to_former_servers(&known)?);
        if servers.len() < 2 {
            return Ok(());
        }
        let answers =
            ask_every_server(servers, &session.identity, &known).await;

        let _account_update = self.lock_account_updates().await;
        self.require_current_identity(&session)?;
        let own_id = session.identity.device_id();
        let record = self.trusted_devices.change(|record| {
            learn_revocations(record, &own_id, &answers);
            Ok(record.clone())
        })?;
        let saved_group = self.device_files.load_server_group()?;
        let saved_term = saved_group.and_then(|group| group.term);
        let views = answers.into_iter().map(|answer| answer.view).collect();
        let newer_group =
            choose_newer_group(&record, saved_term.as_ref(), views);
        let has_removed_leader = saved_term
            .is_some_and(|saved| record.is_removed(&saved.claimed_by));
        match newer_group {
            Some(group) if has_removed_leader => {
                self.replace_removed_group(&group)
            }
            Some(group) => self.remember_server_group(&group),
            None => self.leave_removed_servers(),
        }
    }

    fn connect_to_former_servers(
        &self,
        known: &TrustRecord,
    ) -> Result<Vec<ServerClient>, NodeError> {
        let mut clients = Vec::new();
        for member in self.device_files.load_former_servers()? {
            if known.is_trusted_client(&member.membership.device_id) {
                let address = ServerAddress::Peer(member.address);
                clients.extend(self.connect_to_server(&address));
            }
        }
        Ok(clients)
    }
}

struct ServerAnswer {
    view: ServerGroupView,
    listed_devices: Vec<Device>,
}

fn learn_revocations(
    record: &mut TrustRecord,
    own_id: &DeviceId,
    answers: &[ServerAnswer],
) {
    let mut listed_devices = Vec::new();
    let mut revocations = Vec::new();
    for answer in answers {
        listed_devices.extend_from_slice(&answer.listed_devices);
        revocations.extend_from_slice(&answer.view.revocations);
    }
    record.learn_revocations(own_id, &listed_devices, &revocations);
}

async fn ask_server(
    server: ServerClient,
    identity: Arc<DeviceIdentity>,
    known: Arc<TrustRecord>,
) -> Result<ServerAnswer, NodeError> {
    let signed = server.signed(&identity);
    let view = signed.probe_server_group().await?;
    let names_unknown_revoker = view.revocations.iter().any(|revocation| {
        !known.is_removed(&revocation.device_id)
            && !known.is_removed(&revocation.revoked_by)
            && !known.is_trusted_client(&revocation.revoked_by)
    });
    let listed_devices = if names_unknown_revoker {
        signed.list_unproven_devices().await.unwrap_or_default()
    } else {
        Vec::new()
    };
    Ok(ServerAnswer {
        view,
        listed_devices,
    })
}

async fn ask_every_server(
    servers: Vec<ServerClient>,
    identity: &Arc<DeviceIdentity>,
    known: &Arc<TrustRecord>,
) -> Vec<ServerAnswer> {
    let mut asking = JoinSet::new();
    for server in servers {
        asking.spawn(ask_server(
            server,
            Arc::clone(identity),
            Arc::clone(known),
        ));
    }
    let mut answers = Vec::new();
    while let Some(asked) = asking.join_next().await {
        if let Ok(Ok(answer)) = asked {
            answers.push(answer);
        }
    }
    answers
}
