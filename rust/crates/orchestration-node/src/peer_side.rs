mod announcer;
mod file_connect;
mod known_devices;
mod live_connect;
mod live_watches;
mod runner_link;
mod terminal_connect;

use std::collections::BTreeMap;
use std::mem;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_link::PeerLinkReceiver;
use orchestration_p2p::surroundings::NetworkReach;
use serde::Serialize;
use tokio::time::timeout;

pub(crate) use announcer::start_announcer;
pub(crate) use file_connect::ask_runner_for_files;
pub(crate) use known_devices::keep_devices_known;
pub(crate) use live_connect::{connect_to_runner, find_active_runner};
pub(crate) use live_watches::LiveWatches;
pub(crate) use runner_link::find_runner_link;
pub(crate) use terminal_connect::connect_terminal;

use crate::device_files::write_json_file;
use crate::direct_answers::DirectAnswers;
use crate::link_point::LinkPoint;
use crate::node::Node;
use crate::node_error::NodeError;

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct AnnouncementState {
    pub(crate) published_address: Option<PeerAddress>,
    pub(crate) problem: Option<String>,
    #[serde(skip)]
    publisher: Option<DeviceId>,
}

#[derive(Debug)]
pub(crate) struct PeerSide {
    front_door: FrontDoor,
    link_point: Mutex<Arc<LinkPoint>>,
    pub(crate) direct_answers: DirectAnswers,
    pub(crate) watches: LiveWatches,
    announcement: Mutex<AnnouncementState>,
    reach_choice: Mutex<()>,
}

impl PeerSide {
    pub(crate) fn open(
        front_door: FrontDoor,
        node: &Node,
    ) -> Result<Self, NodeError> {
        let link_point = open_link_point(&front_door, node)?;
        Ok(Self {
            direct_answers: DirectAnswers::new(front_door.clone()),
            front_door,
            link_point: Mutex::new(link_point),
            watches: LiveWatches::default(),
            announcement: Mutex::new(AnnouncementState::default()),
            reach_choice: Mutex::default(),
        })
    }

    pub(crate) fn front_door(&self) -> &FrontDoor {
        &self.front_door
    }

    pub(crate) fn choose_reach(
        &self,
        record_path: &Path,
        reach: NetworkReach,
    ) -> Result<(), NodeError> {
        let _choice = self
            .reach_choice
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        write_json_file(record_path, &reach)?;
        self.front_door.set_reach(reach);
        Ok(())
    }

    pub(crate) fn link_point(&self) -> Arc<LinkPoint> {
        Arc::clone(&self.lock_link_point())
    }

    fn know_devices(&self, addresses: BTreeMap<DeviceId, PeerAddress>) {
        let known_addresses = addresses.values().cloned().collect();
        self.link_point().know_devices(known_addresses);
        self.direct_answers.note_devices(addresses);
    }

    pub(crate) async fn renew_link_point(
        &self,
        node: &Node,
    ) -> Result<(), NodeError> {
        let renewed = open_link_point(&self.front_door, node)?;
        let previous = mem::replace(&mut *self.lock_link_point(), renewed);
        *self.lock_announcement() = AnnouncementState::default();
        previous.close().await;
        Ok(())
    }

    pub(crate) fn current_address(&self) -> PeerAddress {
        self.link_point().address()
    }

    pub(crate) fn announcement(&self) -> AnnouncementState {
        self.lock_announcement().clone()
    }

    fn is_published(
        &self,
        address: &PeerAddress,
        publisher: &DeviceId,
    ) -> bool {
        let announcement = self.lock_announcement();
        announcement.published_address.as_ref() == Some(address)
            && announcement.publisher.as_ref() == Some(publisher)
    }

    fn record_published(&self, address: PeerAddress, publisher: DeviceId) {
        let mut announcement = self.lock_announcement();
        announcement.published_address = Some(address);
        announcement.problem = None;
        announcement.publisher = Some(publisher);
    }

    fn record_problem(&self, problem: &NodeError) {
        self.lock_announcement().problem = Some(problem.to_string());
    }

    fn lock_link_point(&self) -> MutexGuard<'_, Arc<LinkPoint>> {
        self.link_point
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_announcement(&self) -> MutexGuard<'_, AnnouncementState> {
        self.announcement
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

async fn wait_for_answer(
    receiver: &mut PeerLinkReceiver,
    longest_wait: Duration,
) -> Result<Option<Vec<u8>>, NodeError> {
    timeout(longest_wait, receiver.wait_for_frame())
        .await
        .map_err(|_| NodeError::LinkTimedOut)??;
    Ok(receiver.receive_frame().await?)
}

fn open_link_point(
    front_door: &FrontDoor,
    node: &Node,
) -> Result<Arc<LinkPoint>, NodeError> {
    let peer_secret = node.find_or_create_peer_secret()?;
    let link_point = Arc::new(LinkPoint::open(front_door, &peer_secret)?);
    node.server_dialer().call_from(&link_point);
    Ok(link_point)
}
