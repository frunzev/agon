use std::slice::from_ref;
use std::time::Duration;

use agon_modules::devices::{
    APPLICATION_PROTOCOL_NAME, EndpointSecret, PeerError,
};
use tokio::time::timeout;

use crate::link::front_door_properties::street::open_machine;
use crate::link::own_machine::{inside_own_machine, open_peer};

const PATIENCE: Duration = Duration::from_secs(3);

pub async fn is_heard_in_crowd(
    secrets: &[EndpointSecret; 2],
    silent_secrets: &[EndpointSecret],
) -> Result<bool, PeerError> {
    let [caller_secret, home_secret] = secrets;
    let (home, home_address) = open_peer(home_secret)?;
    let (caller, caller_address) = open_peer(caller_secret)?;
    let mut silent_machines = Vec::new();
    let mut paired = vec![caller_address.clone()];
    for silent_secret in silent_secrets {
        let machine = open_machine(silent_secret, &inside_own_machine())?;
        paired.push(machine.address.clone());
        silent_machines.push(machine);
    }
    home.know_only(&paired)?;
    caller.know_only(from_ref(&home_address))?;

    let mut silent_links = Vec::new();
    for machine in &silent_machines {
        machine.endpoint.know_only(from_ref(&home_address))?;
        let calling = machine
            .endpoint
            .connect(&home_address, APPLICATION_PROTOCOL_NAME);
        silent_links.push(calling.await?);
    }

    let linking = async {
        tokio::try_join!(caller.connect(&home_address), home.accept())
    };
    let linked = timeout(PATIENCE, linking).await;
    let Ok(Ok((_link, guest))) = linked else {
        return Ok(false);
    };
    let caller_key = caller_address.endpoint_public_key;
    Ok(guest.sender.remote_public_key() == caller_key)
}
