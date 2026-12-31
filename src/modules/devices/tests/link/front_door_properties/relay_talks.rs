use std::time::Duration;

use agon_modules::devices::{
    EndpointSecret, NetworkReach, PeerConnection, PeerError, PeerStream,
    RunnerLink, Surroundings,
};
use tokio::time::timeout;

use crate::link::front_door_properties::broken_calls::collect_refusals;
use crate::link::front_door_properties::false_courier::{
    call_courier, open_iroh, read_courier_key,
};
use crate::link::front_door_properties::linked_pair::{
    on_another_network, start_talking, tell_both_ways,
};
use crate::link::front_door_properties::relay_post::RelayPost;
use crate::link::front_door_properties::town::{Machine, pair};
use crate::link::own_machine::inside_own_machine;

const FINDING_TIME: Duration = Duration::from_secs(15);
const SILENCE: Duration = Duration::from_secs(2);

struct LinkedMachines {
    _laptop: Machine,
    home: Machine,
    link: PeerConnection,
    _guest: PeerConnection,
    talk: [PeerStream; 2],
    post: RelayPost,
}

async fn link_through_post(
    secrets: &[EndpointSecret; 2],
    laptop_surroundings: Surroundings,
) -> Result<LinkedMachines, PeerError> {
    let post = RelayPost::open().await?;
    let laptop = post.open_machine(&secrets[0], laptop_surroundings)?;
    let home = post.open_machine(&secrets[1], inside_own_machine())?;
    pair(&laptop, &home)?;
    let (link, guest) =
        tokio::try_join!(laptop.dial(&home.address), home.endpoint.accept())?;
    let talk = start_talking(&link, &guest).await?;
    Ok(LinkedMachines {
        _laptop: laptop,
        home,
        link,
        _guest: guest,
        talk,
        post,
    })
}

async fn tell_until_heard(talk: &mut [PeerStream; 2]) -> [bool; 2] {
    let telling =
        async { while tell_both_ways(talk).await != [true, true] {} };
    [timeout(FINDING_TIME, telling).await.is_ok(); 2]
}

pub async fn talk_while_moving(
    secrets: [EndpointSecret; 2],
) -> Result<([[bool; 2]; 2], RunnerLink), PeerError> {
    let mut linked = link_through_post(&secrets, inside_own_machine()).await?;
    let before = tell_both_ways(&mut linked.talk).await;
    let elsewhere = on_another_network().networks;
    let _has_moved = linked.home.front_door.set_networks(elsewhere);
    linked.home.front_door.find_known_devices().await;
    let after = tell_until_heard(&mut linked.talk).await;
    Ok(([before, after], linked.link.link_kind()))
}

pub async fn talk_until_revoked(
    secrets: [EndpointSecret; 2],
) -> Result<[[bool; 2]; 2], PeerError> {
    let mut linked = link_through_post(&secrets, on_another_network()).await?;
    let before = tell_both_ways(&mut linked.talk).await;
    linked.home.endpoint.know_only(&[])?;
    let after = tell_both_ways(&mut linked.talk).await;
    Ok([before, after])
}

pub async fn talk_until_kept_home(
    secrets: [EndpointSecret; 2],
) -> Result<[[bool; 2]; 2], PeerError> {
    let mut linked = link_through_post(&secrets, on_another_network()).await?;
    let before = tell_both_ways(&mut linked.talk).await;
    let front_door = &linked.home.front_door;
    front_door.set_reach(NetworkReach::SameNetworkOnly);
    let after = tell_both_ways(&mut linked.talk).await;
    Ok([before, after])
}

#[derive(Debug)]
pub struct BrokenTalk {
    pub refusals: Vec<Vec<u8>>,
    pub hidden_keys: [Vec<u8>; 2],
    pub words_told: [[bool; 2]; 2],
}

pub async fn send_broken_calls(
    secrets: [EndpointSecret; 3],
    calls: &[Vec<u8>],
) -> Result<BrokenTalk, PeerError> {
    let [laptop_secret, home_secret, stranger_secret] = secrets;
    let known = [laptop_secret, home_secret];
    let mut linked = link_through_post(&known, on_another_network()).await?;
    let before = tell_both_ways(&mut linked.talk).await;
    let home = &linked.home.address;
    let relays = &linked.post.relays;
    let refusals =
        collect_refusals(*stranger_secret, relays, home, calls).await?;
    let hidden_keys = [
        home.endpoint_public_key.to_vec(),
        home.door_public_key.to_vec(),
    ];
    let after = tell_both_ways(&mut linked.talk).await;
    Ok(BrokenTalk {
        refusals,
        hidden_keys,
        words_told: [before, after],
    })
}

pub async fn is_answered_through_relay(
    secrets: [EndpointSecret; 3],
) -> Result<bool, PeerError> {
    let [laptop_secret, home_secret, stranger_secret] = secrets;
    let known = [laptop_secret, home_secret];
    let linked = link_through_post(&known, on_another_network()).await?;
    let relays = &linked.post.relays;
    let stranger = open_iroh(*stranger_secret, relays).await?;
    let courier_key = read_courier_key(&linked.home.address)?;
    let calling = call_courier(&stranger, relays, courier_key);
    Ok(timeout(SILENCE, calling).await.is_ok())
}
