use std::sync::Arc;

use super::SandboxProject;
use crate::agents::{MachineRemovals, SandboxMachine};

#[derive(Debug)]
pub struct RescuedMachine {
    pub(crate) machine: Option<SandboxMachine>,
    pub(crate) project: Option<Arc<SandboxProject>>,
    pub(crate) removals: MachineRemovals,
}

impl Drop for RescuedMachine {
    fn drop(&mut self) {
        let machine = self.machine.take();
        let Some(project) = self.project.take() else {
            return;
        };
        self.removals.begin(async move {
            project.rescue().await;
            drop(machine);
        });
    }
}
