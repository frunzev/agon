use chrono::{DateTime, Utc};

use super::request_bodies::RequestBodies;
use super::server_error::ServerError;
use super::signed_request::AuthenticatedDevice;
use crate::changes::Change;
use crate::encryption::RequestSignature;
use crate::ids::DeviceId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrustedSender {
    pub device: AuthenticatedDevice,
    pub signing_public_key: Vec<u8>,
}

pub trait ServerDesk: Send + Sync + 'static {
    type State;

    fn now(&self) -> DateTime<Utc>;

    fn request_bodies(&self) -> &RequestBodies;

    fn find_trusted_sender(
        &self,
        sender: &DeviceId,
    ) -> Result<TrustedSender, ServerError>;

    fn admit_request(
        &self,
        signature: &RequestSignature,
        now: DateTime<Utc>,
    ) -> Result<(), ServerError>;

    fn read<Output>(
        &self,
        reader: impl FnOnce(&Self::State) -> Result<Output, ServerError>,
    ) -> Result<Output, ServerError>;

    fn apply<Outcome>(
        &self,
        acting_device: &DeviceId,
        change: impl FnOnce(
            &mut Self::State,
            DateTime<Utc>,
        ) -> Result<Change<Outcome>, ServerError>,
    ) -> Result<Outcome, ServerError>;
}
