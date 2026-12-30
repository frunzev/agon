use std::collections::BTreeMap;
use std::sync::Arc;

use agon_shared::clock::Clock;
use agon_shared::encryption::DeviceIdentity;
use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::requirements::fleet::{Fleet, WORKSPACE_NAME};
use crate::support::requirements::fleet_machines::PendingJoin;
use crate::support::requirements::fleet_work::PlannedStep;
use crate::support::requirements::machine_identities::read_device_identity;
use crate::support::requirements::shifted_clock::ShiftedClock;
use crate::support::requirements::signed_calls::{CallAnswer, SignedCall};

const DEFAULT_CLIENT_NAME: &str = "laptop";
const WORK_STEP_NAME: &str = "work";
const AGENT_KEY_PREFIX: &str = "agent-key-";

#[derive(Debug)]
pub struct StartedTask {
    pub run_id: String,
}

#[derive(Debug)]
pub struct ApprovalAttempt {
    pub approval_id: String,
    pub outcome: Result<Value, String>,
}

#[derive(Debug, Default)]
pub struct CommunicationWorld {
    fleet: Option<Fleet>,
    pub server_clock: Arc<ShiftedClock>,
    pub client_name: Option<String>,
    pub unpaired_machines: BTreeMap<String, DeviceIdentity>,
    pub sent_call: Option<SignedCall>,
    pub last_answer: Option<CallAnswer>,
    pub saved_task_id: Option<String>,
    pub pending_join: Option<PendingJoin>,
    pub shown_session: Option<Value>,
    pub join_attempt: Option<Result<Value, String>>,
    pub started_task: Option<StartedTask>,
    pub address_outcome: Option<Result<Value, String>>,
    pub written_log: Option<String>,
    pub approval_attempt: Option<ApprovalAttempt>,
    next_agent_number: u32,
}

impl CommunicationWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        if self.fleet.is_none() {
            let client_name = self.client_name();
            let server_clock: Arc<dyn Clock> = self.server_clock.clone();
            let fleet =
                Fleet::start_with(&client_name, WORKSPACE_NAME, server_clock)?;
            self.fleet = Some(fleet);
        }
        self.fleet
            .as_mut()
            .ok_or_else(|| "the fleet is missing".into())
    }

    pub fn client_name(&self) -> String {
        let named = self.client_name.as_deref();
        named.unwrap_or(DEFAULT_CLIENT_NAME).to_owned()
    }

    pub fn plan_step(&mut self) -> PlannedStep {
        self.next_agent_number += 1;
        PlannedStep {
            name: WORK_STEP_NAME.to_owned(),
            agent_key: format!("{AGENT_KEY_PREFIX}{}", self.next_agent_number),
        }
    }

    pub fn identity_of(
        &mut self,
        machine_name: &str,
    ) -> Result<DeviceIdentity, String> {
        if let Some(identity) = self.unpaired_machines.get(machine_name) {
            let secret = identity.secret_bytes();
            return DeviceIdentity::from_secret_bytes(secret.as_slice())
                .map_err(describe);
        }
        let is_client = machine_name == self.client_name();
        let fleet = self.fleet()?;
        let data_folder = if is_client {
            fleet.client_data_folder().to_path_buf()
        } else {
            fleet.runner_data_folder(machine_name)?
        };
        read_device_identity(&data_folder)
    }

    pub fn answer(&self) -> Result<&CallAnswer, String> {
        let answer = self.last_answer.as_ref();
        answer.ok_or_else(|| "no request was sent".to_owned())
    }
}
