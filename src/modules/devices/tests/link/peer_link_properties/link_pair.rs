use std::io;
use std::slice::from_ref;

use agon_modules::devices::{
    EndpointKeys, EndpointSecret, FrontDoor, PeerAddress, PeerEndpoint,
    PeerError, PeerLink, ServiceEndpoint,
};
use tokio::runtime::{Builder, Runtime};

use crate::link::own_machine::{OWN_IP, inside_own_machine, open_peer};

pub fn build_runtime() -> io::Result<Runtime> {
    Builder::new_current_thread().enable_all().build()
}

pub fn open_plain_caller(
    secret: &EndpointSecret,
) -> Result<(ServiceEndpoint, PeerAddress), PeerError> {
    let front_door = FrontDoor::open(OWN_IP, &[], inside_own_machine())?;
    let endpoint = ServiceEndpoint::open(&front_door, secret, Vec::new())?;
    let keys = EndpointKeys::from_secret(secret);
    Ok((endpoint, keys.address_at(vec![front_door.place()])))
}

pub struct LinkedPeers {
    pub dialing: PeerEndpoint,
    pub answering: PeerEndpoint,
    pub dialed: PeerLink,
    pub answered: PeerLink,
}

pub async fn link_two_peers(
    dialing_secret: &EndpointSecret,
    answering_secret: &EndpointSecret,
) -> Result<LinkedPeers, PeerError> {
    let (dialing, dialing_address) = open_peer(dialing_secret)?;
    let (answering, answering_address) = open_peer(answering_secret)?;
    dialing.know_only(from_ref(&answering_address))?;
    answering.know_only(&[dialing_address])?;
    let (dialed, answered) = tokio::try_join!(
        dialing.connect(&answering_address),
        answering.accept(),
    )?;
    Ok(LinkedPeers {
        dialing,
        answering,
        dialed,
        answered,
    })
}
