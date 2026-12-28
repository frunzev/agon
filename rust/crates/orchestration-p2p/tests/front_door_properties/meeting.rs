use std::io::ErrorKind;
use std::net::SocketAddr;

use orchestration_core::device::RunnerLink;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;

use crate::mortal_binder::{
    Fate, LIVES_ON, MortalBinder, open_mortal_machine,
};
use crate::own_machine::{OWN_IP, inside_own_machine};
use crate::recorded_road::Traffic;
use crate::street::{Street, Way, open_machine};
use crate::town::{ANY_PORT, Machine, build_runtime, hear_echo};

#[derive(Debug)]
pub struct MeetingPlan {
    pub caller_surroundings: Surroundings,
    pub caller_fates: Vec<Fate>,
    pub listener_surroundings: Surroundings,
    pub way: Way,
    pub words: Vec<String>,
}

impl Default for MeetingPlan {
    fn default() -> Self {
        Self {
            caller_surroundings: inside_own_machine(),
            caller_fates: Vec::new(),
            listener_surroundings: inside_own_machine(),
            way: Way::default(),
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
    pub is_another_computer_called: bool,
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
    let [caller_secret, listener_secret, other_secret] = secrets;
    let mut caller = open_caller(caller_secret, plan)?;
    let listener = open_machine(listener_secret, &plan.listener_surroundings)?;
    let addresses = [caller.address.clone(), listener.address.clone()];
    let street =
        Street::build(plan.way, &caller, listener, other_secret).await?;
    street.start_listening(&caller)?;

    let mut link_kind = None;
    let mut heard_words = Vec::new();
    for word in &plan.words {
        let said = say(&caller, &street, plan.way, word).await?;
        link_kind = said.as_ref().map(|(link_kind, _)| *link_kind);
        heard_words.extend(said.map(|(_, heard_word)| heard_word));

        drop(caller);
        caller = open_caller(caller_secret, plan)?;
    }

    Ok(Meeting {
        link_kind,
        heard_words,
        road: street.road.traffic(),
        road_back: street.road_back.traffic(),
        addresses,
        is_outside_place_called: street.is_outside_place_called()?,
        is_another_computer_called: street.is_another_computer_called()?,
    })
}

fn open_caller(
    secret: &EndpointSecret,
    plan: &MeetingPlan,
) -> Result<Machine, PeerError> {
    let fates = plan.caller_fates.clone();
    let binder = MortalBinder::new(fates, LIVES_ON, ErrorKind::NotConnected);
    let place = SocketAddr::new(OWN_IP, ANY_PORT);
    let surroundings = plan.caller_surroundings.clone();
    open_mortal_machine(secret, place, binder, surroundings)
}

async fn say(
    caller: &Machine,
    street: &Street,
    way: Way,
    word: &str,
) -> Result<Option<(RunnerLink, String)>, PeerError> {
    let known_to_caller = &street.known_to_caller;
    caller.endpoint.know_only(known_to_caller)?;
    let listener = &known_to_caller[0];
    let link = match way {
        Way::Open => caller.dial(listener).await?,
        Way::Blocked | Way::Forbidden => {
            let Ok(link) = caller.dial_in_vain(listener).await else {
                return Ok(None);
            };
            link
        }
    };

    let echo = hear_echo(&link, word.as_bytes()).await?;
    let heard_word = String::from_utf8_lossy(&echo).into_owned();
    Ok(Some((link.link_kind(), heard_word)))
}
