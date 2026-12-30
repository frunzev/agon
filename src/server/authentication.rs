use agon_shared::answering::{
    AuthenticatedDevice, RequestBodies, ServerDesk, ServerError, TrustedSender,
};
use agon_shared::changes::Change;
use agon_shared::encryption::RequestSignature;
use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};
use orchestration_api::accounts::PAIR_AGAIN_REFUSAL;
use orchestration_core::device::{Device, DeviceRole};

use crate::server::Server;
use crate::stored_state::StoredState;

impl ServerDesk for Server {
    type State = StoredState;

    fn now(&self) -> DateTime<Utc> {
        Self::now(self)
    }

    fn request_bodies(&self) -> &RequestBodies {
        Self::request_bodies(self)
    }

    fn find_trusted_sender(
        &self,
        sender: &DeviceId,
    ) -> Result<TrustedSender, ServerError> {
        let device = find_trusted_device(self, sender)?;
        let (is_client, is_runner) = match device.role {
            DeviceRole::Client => (true, false),
            DeviceRole::Runner => (false, true),
            DeviceRole::ClientAndRunner => (true, true),
        };
        Ok(TrustedSender {
            device: AuthenticatedDevice {
                device_id: device.id,
                is_client,
                is_runner,
            },
            signing_public_key: device.signing_public_key,
        })
    }

    fn admit_request(
        &self,
        signature: &RequestSignature,
        now: DateTime<Utc>,
    ) -> Result<(), ServerError> {
        Self::admit_request(self, signature, now)
    }

    fn read<Output>(
        &self,
        reader: impl FnOnce(&StoredState) -> Result<Output, ServerError>,
    ) -> Result<Output, ServerError> {
        Self::read(self, reader)
    }

    fn apply<Outcome>(
        &self,
        acting_device: &DeviceId,
        change: impl FnOnce(
            &mut StoredState,
            DateTime<Utc>,
        ) -> Result<Change<Outcome>, ServerError>,
    ) -> Result<Outcome, ServerError> {
        Self::apply(self, acting_device, change)
    }
}

fn find_trusted_device(
    server: &Server,
    device_id: &DeviceId,
) -> Result<Device, ServerError> {
    let device = server
        .read(|state| Ok(state.devices.get(device_id).cloned()))?
        .ok_or(ServerError::Unauthenticated("the device is not paired"))?;
    if device.revoked {
        return Err(ServerError::Forbidden("the device has been revoked"));
    }
    let is_founder = device.approved_by.is_none();
    if device.grant.is_none() && !is_founder {
        return Err(ServerError::Forbidden(PAIR_AGAIN_REFUSAL));
    }
    Ok(device)
}
