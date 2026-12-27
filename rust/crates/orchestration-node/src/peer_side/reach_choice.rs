use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::surroundings::NetworkReach;

use crate::device_files::write_json_file;
use crate::link_network::limit_reach;
use crate::node_configuration::LinkNetworkChoice;
use crate::node_error::NodeError;

#[derive(Debug)]
pub(crate) struct ReachChoice {
    front_door: FrontDoor,
    link_network: LinkNetworkChoice,
    record_path: PathBuf,
    chosen_reach: Mutex<NetworkReach>,
}

impl ReachChoice {
    pub(crate) fn new(
        front_door: &FrontDoor,
        link_network: LinkNetworkChoice,
        record_path: &Path,
        chosen_reach: NetworkReach,
    ) -> Self {
        Self {
            front_door: front_door.clone(),
            link_network,
            record_path: record_path.to_path_buf(),
            chosen_reach: Mutex::new(chosen_reach),
        }
    }

    pub(crate) fn chosen_reach(&self) -> NetworkReach {
        *self.lock_chosen_reach()
    }

    pub(crate) fn choose(&self, reach: NetworkReach) -> Result<(), NodeError> {
        let mut chosen_reach = self.lock_chosen_reach();
        write_json_file(&self.record_path, &reach)?;
        self.front_door
            .set_reach(limit_reach(self.link_network, reach));
        *chosen_reach = reach;
        Ok(())
    }

    fn lock_chosen_reach(&self) -> MutexGuard<'_, NetworkReach> {
        self.chosen_reach
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
