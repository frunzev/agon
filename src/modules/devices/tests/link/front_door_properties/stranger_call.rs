use std::net::UdpSocket;
use std::time::Duration;

use agon_modules::devices::{EndpointSecret, PeerError};
use tokio::time::sleep;

use crate::link::front_door_properties::linked_pair::has_mail;
use crate::link::front_door_properties::street::open_machine;
use crate::link::front_door_properties::town::pair;
use crate::link::own_machine::{OWN_IP, inside_own_machine};

const ANSWERING_TIME: Duration = Duration::from_millis(300);

pub async fn is_stranger_answered(
    secrets: &[EndpointSecret; 2],
    message: &str,
) -> Result<bool, PeerError> {
    let home = open_machine(&secrets[0], &inside_own_machine())?;
    let laptop = open_machine(&secrets[1], &inside_own_machine())?;
    pair(&laptop, &home)?;
    home.start_echoing();

    let stranger = UdpSocket::bind((OWN_IP, 0)).map_err(PeerError::Socket)?;
    stranger
        .send_to(message.as_bytes(), home.place())
        .map_err(PeerError::Socket)?;
    sleep(ANSWERING_TIME).await;
    has_mail(&stranger).map_err(PeerError::Socket)
}
