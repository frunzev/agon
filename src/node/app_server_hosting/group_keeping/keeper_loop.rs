use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use orchestration_api::server_group::ServerGroupView;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::leader_watch::LeaderWatch;
use orchestration_core::server_group::{
    ServerMember, ServerStanding, ServerTerm,
};
use orchestration_core::server_keeping::KeeperObservation;
use orchestration_security::identity::DeviceIdentity;
use orchestration_server::SharedServer;
use tokio::sync::mpsc::{self, Sender};
use tokio::time::sleep;

use super::file_refreshing::refresh_files_from_leaders;
use super::keeper_actions::{apply_action, choose_action};
use super::keeper_signals::{is_refusal, is_silence, remember_term};
use super::member_links::MemberLinks;
use super::sign_own_member;
use super::takeover_asking::TakeoverAsking;
use crate::app_server_hosting::hosted_endpoint::HostedEndpoint;
use crate::app_server_hosting::hosting_logging::log_keeper_problem;
use crate::device_trust::TrustedDevices;
use crate::node_error::NodeError;
use crate::server_client::{PeerDialer, ServerClient};

const GROUP_CHECK_INTERVAL: Duration = Duration::from_secs(5);
const RETRY_PAUSE: Duration = Duration::from_secs(1);
const WHOLE_STATE_REVISION: u64 = 0;
const WAITING_REFRESH_LIMIT: usize = 1;
const REMOVAL_RECORD_FILE_NAME: &str = "removed-from-server-group";

#[derive(Debug)]
pub(crate) struct KeeperContext {
    pub(crate) server: SharedServer,
    pub(crate) endpoint: Arc<HostedEndpoint>,
    pub(crate) identity: Arc<DeviceIdentity>,
    pub(crate) dialer: Arc<PeerDialer>,
    pub(crate) trusted_devices: Arc<TrustedDevices>,
    pub(crate) takeover_asking: Arc<TakeoverAsking>,
    pub(crate) leader_watch: LeaderWatch,
    pub(crate) takeover_after: Duration,
}

#[derive(Debug)]
pub(super) struct KeeperMemory {
    pub(super) followed: Option<DeviceId>,
    pub(super) known_term: Option<ServerTerm>,
    pub(super) watch: LeaderWatch,
    links: MemberLinks,
    reached_leaders: Sender<ServerClient>,
}

pub(crate) async fn keep_group(context: KeeperContext) {
    let (reached_leaders, waiting_leaders) =
        mpsc::channel(WAITING_REFRESH_LIMIT);
    tokio::join!(
        run_rounds(&context, reached_leaders),
        refresh_files_from_leaders(&context, waiting_leaders),
    );
}

async fn run_rounds(
    context: &KeeperContext,
    reached_leaders: Sender<ServerClient>,
) {
    let links = MemberLinks::new(
        Arc::clone(&context.identity),
        Arc::clone(&context.dialer),
    );
    let mut memory = KeeperMemory {
        followed: None,
        known_term: None,
        watch: context.leader_watch.clone(),
        links,
        reached_leaders,
    };
    loop {
        let Err(problem) = run_round(context, &mut memory).await else {
            continue;
        };
        context.takeover_asking.withdraw();
        log_keeper_problem(&problem);
        if matches!(problem, NodeError::RemovedFromServerGroup) {
            return;
        }
        sleep(RETRY_PAUSE).await;
    }
}

async fn run_round(
    context: &KeeperContext,
    memory: &mut KeeperMemory,
) -> Result<(), NodeError> {
    if find_removal_record(context).try_exists()? {
        return Err(NodeError::RemovedFromServerGroup);
    }
    let view = describe_group(context)?;
    memory.links.remember_addresses(&view.group);
    match view.standing {
        ServerStanding::Active => {
            sleep(GROUP_CHECK_INTERVAL).await;
            register_own_address(context)?;
        }
        ServerStanding::Backup => {
            follow_leader(context, memory, &view).await?;
        }
    }
    decide_and_act(context, memory).await
}

async fn follow_leader(
    context: &KeeperContext,
    memory: &mut KeeperMemory,
    view: &ServerGroupView,
) -> Result<(), NodeError> {
    let Some(leader) = choose_other_leader(context, memory, view) else {
        return Ok(());
    };
    let is_term_server = view.group.active_server_id() == Some(&leader);
    let after_revision = if is_term_server {
        view.revision
    } else {
        WHOLE_STATE_REVISION
    };
    match memory.links.fetch_replica(&leader, after_revision).await {
        Ok(Some(replica_bytes)) => {
            memory.watch.forget_copy(Utc::now());
            take_copy(context, memory, &replica_bytes, &leader).await?;
        }
        Ok(None) => {}
        Err(problem) if is_silence(&problem) => {
            sleep(RETRY_PAUSE).await;
            return Ok(());
        }
        Err(problem) if is_refusal(&problem) => {
            fs::write(find_removal_record(context), b"")?;
            return Err(NodeError::RemovedFromServerGroup);
        }
        Err(problem) => {
            memory.watch.forget_copy(Utc::now());
            return Err(problem);
        }
    }
    memory.watch.reach(&leader, Utc::now());
    let leader_client = memory.links.client_for(&leader)?;
    let _refresh_offer = memory.reached_leaders.try_send(leader_client);
    let refreshed = describe_group(context)?;
    let Some(member) = find_moved_member(context, &refreshed) else {
        return Ok(());
    };
    memory.links.send_own_member(&leader, member).await
}

async fn take_copy(
    context: &KeeperContext,
    memory: &mut KeeperMemory,
    replica_bytes: &[u8],
    leader: &DeviceId,
) -> Result<(), NodeError> {
    let Err(refusal) = install_copy(context, replica_bytes, leader) else {
        return Ok(());
    };
    let record = context.trusted_devices.read()?;
    let missed_revocations = context
        .server
        .find_returning_devices(replica_bytes, &record)?;
    for device_id in &missed_revocations {
        memory.links.revoke_device(leader, device_id).await?;
    }
    Err(refusal)
}

fn install_copy(
    context: &KeeperContext,
    replica_bytes: &[u8],
    leader: &DeviceId,
) -> Result<(), NodeError> {
    context.trusted_devices.change(|record| {
        *record =
            context
                .server
                .install_replica(replica_bytes, leader, record)?;
        Ok(())
    })
}

async fn decide_and_act(
    context: &KeeperContext,
    memory: &mut KeeperMemory,
) -> Result<(), NodeError> {
    let view = describe_group(context)?;
    let own_server_id = context.server.device_id();
    let contact = memory.watch.look(Utc::now());
    let names_this_server =
        view.group.active_server_id() == Some(&own_server_id);
    let needs_probes = match view.standing {
        ServerStanding::Active => view.group.has_backups(),
        ServerStanding::Backup => {
            let silence_after_missed_copy =
                context.takeover_after.min(RETRY_PAUSE);
            names_this_server
                || contact.is_none_or(|contact| {
                    contact.silence >= silence_after_missed_copy
                })
        }
    };
    let probes = if needs_probes {
        let own_list = context
            .server
            .read(|state| Ok(state.devices.values().cloned().collect()))?;
        let record = context.trusted_devices.learn(own_list)?;
        memory
            .links
            .probe_members(&view.group, &own_server_id, &record)
            .await
    } else {
        Vec::new()
    };
    remember_term(&mut memory.known_term, view.group.term.as_ref());
    for probe in &probes {
        remember_term(&mut memory.known_term, probe.term.as_ref());
    }
    if let Some(term) = &memory.known_term {
        let leader = &term.server_id;
        memory
            .watch
            .forget_outdated_copy(leader, &probes, Utc::now());
    }
    let contact = memory.watch.look(Utc::now());
    let observation = KeeperObservation {
        group: &view.group,
        own_server_id: &own_server_id,
        standing: view.standing,
        known_term: memory.known_term.as_ref(),
        probes: &probes,
        last_contact: contact.as_ref(),
        takeover_after: context.takeover_after,
    };
    let action = choose_action(context, &memory.watch, &observation)?;
    apply_action(context, memory, action)
}

fn register_own_address(context: &KeeperContext) -> Result<(), NodeError> {
    let view = describe_group(context)?;
    let Some(member) = find_moved_member(context, &view) else {
        return Ok(());
    };
    context
        .server
        .register_member(&context.identity.device_id(), &member)?;
    Ok(())
}

fn find_moved_member(
    context: &KeeperContext,
    view: &ServerGroupView,
) -> Option<ServerMember> {
    let own_member = view.group.find_member(&context.server.device_id())?;
    if own_member.address == context.endpoint.address() {
        return None;
    }
    let server_key = context.server.public_identity().signing_public_key;
    Some(sign_own_member(
        &context.identity,
        &context.endpoint,
        server_key,
        own_member.membership.joined_at,
    ))
}

fn choose_other_leader(
    context: &KeeperContext,
    memory: &KeeperMemory,
    view: &ServerGroupView,
) -> Option<DeviceId> {
    let own_server_id = context.server.device_id();
    let active_server = view.group.active_server_id();
    let leader = memory.followed.as_ref().or(active_server)?;
    if *leader == own_server_id {
        return None;
    }
    Some(leader.clone())
}

fn describe_group(
    context: &KeeperContext,
) -> Result<ServerGroupView, NodeError> {
    Ok(context.server.describe_group()?)
}

fn find_removal_record(context: &KeeperContext) -> PathBuf {
    let server_directory = &context.server.settings().data_directory;
    server_directory.join(REMOVAL_RECORD_FILE_NAME)
}
