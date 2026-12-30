use std::io::ErrorKind;
use std::net::SocketAddr;
use std::slice::from_ref;

use agon_modules::devices::{
    EndpointSecret, NetworkReach, PeerAddress, PeerError, RunnerLink,
    Surroundings,
};

use crate::link::front_door_properties::false_courier::{FalseCourier, Trick};
use crate::link::front_door_properties::mortal_binder::{
    Fate, LIVES_ON, MortalBinder, open_mortal_machine,
};
use crate::link::front_door_properties::recorded_road::Traffic;
use crate::link::front_door_properties::relay_post::RelayPost;
use crate::link::front_door_properties::street::{Street, Way};
use crate::link::front_door_properties::town::{
    ANY_PORT, Machine, build_runtime, hear_echo,
};
use crate::link::own_machine::{OWN_IP, inside_own_machine};

#[derive(Debug)]
pub struct MeetingPlan {
    pub caller_surroundings: Surroundings,
    pub caller_fates: Vec<Fate>,
    pub listener_surroundings: Surroundings,
    pub way: Way,
    pub trick: Trick,
    pub reaches: [NetworkReach; 2],
    pub words: Vec<String>,
}

impl Default for MeetingPlan {
    fn default() -> Self {
        Self {
            caller_surroundings: inside_own_machine(),
            caller_fates: Vec::new(),
            listener_surroundings: inside_own_machine(),
            way: Way::default(),
            trick: Trick::default(),
            reaches: [NetworkReach::AnyNetwork; 2],
            words: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct Meeting {
    pub link_kind: Option<RunnerLink>,
    pub heard_words: Vec<String>,
    pub road: Traffic,
    pub road_back: Traffic,
    pub addresses: [PeerAddress; 2],
    pub is_outside_place_called: bool,
    pub carried_letters: Vec<Vec<u8>>,
    pub relay_visits: [bool; 2],
}

pub fn hold_meeting(
    plan: &MeetingPlan,
    secrets: &[EndpointSecret; 3],
) -> Result<Meeting, PeerError> {
    let runtime = build_runtime().map_err(PeerError::Socket)?;
    runtime.block_on(meet(plan, secrets))
}

async fn meet(
    plan: &MeetingPlan,
    secrets: &[EndpointSecret; 3],
) -> Result<Meeting, PeerError> {
    let [caller_secret, listener_secret, relay_secret] = secrets;
    let post = RelayPost::open().await?;
    let mut caller = open_caller(caller_secret, plan, &post)?;
    let listener_surroundings = plan.listener_surroundings.clone();
    let listener =
        post.open_machine(listener_secret, listener_surroundings)?;
    listener.front_door.set_reach(plan.reaches[1]);
    let addresses = [caller.address.clone(), listener.address.clone()];
    let victims = [&addresses[0], &addresses[1]];
    let relay =
        FalseCourier::start(**relay_secret, &post.relays, victims).await?;
    relay.notebook().trick = plan.trick;
    let street = Street::build(plan.way, &caller, listener, &relay).await?;
    street.start_listening(&caller, &relay)?;

    let mut link_kind = None;
    let mut heard_words = Vec::new();
    for word in &plan.words {
        let said = say(&caller, &street.known_listener, word).await?;
        link_kind = said.as_ref().map(|(link_kind, _)| *link_kind);
        heard_words.extend(said.map(|(_, heard_word)| heard_word));

        drop(caller);
        caller = open_caller(caller_secret, plan, &post)?;
    }

    let relay_visits = addresses
        .each_ref()
        .map(|address| post.was_visited_by(address));
    Ok(Meeting {
        link_kind,
        heard_words,
        road: street.road.traffic(),
        road_back: street.road_back.traffic(),
        addresses,
        is_outside_place_called: street.is_outside_place_called()?,
        carried_letters: relay.notebook().letters.clone(),
        relay_visits,
    })
}

fn open_caller(
    secret: &EndpointSecret,
    plan: &MeetingPlan,
    post: &RelayPost,
) -> Result<Machine, PeerError> {
    let fates = plan.caller_fates.clone();
    let binder = MortalBinder::new(fates, LIVES_ON, ErrorKind::NotConnected);
    let place = SocketAddr::new(OWN_IP, ANY_PORT);
    let surroundings = plan.caller_surroundings.clone();
    let caller =
        open_mortal_machine(secret, place, binder, surroundings, Some(post))?;
    caller.front_door.set_reach(plan.reaches[0]);
    Ok(caller)
}

async fn say(
    caller: &Machine,
    listener: &PeerAddress,
    word: &str,
) -> Result<Option<(RunnerLink, String)>, PeerError> {
    caller.endpoint.know_only(from_ref(listener))?;
    let Ok(link) = caller.dial(listener).await else {
        return Ok(None);
    };

    let echo = hear_echo(&link, word.as_bytes()).await?;
    let heard_word = String::from_utf8_lossy(&echo).into_owned();
    Ok(Some((link.link_kind(), heard_word)))
}
