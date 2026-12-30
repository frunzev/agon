use std::time::Duration;

use agon_shared::ids::DeviceId;

use crate::devices::shared::{ServerGroup, ServerStanding, ServerTerm};

pub const SHORTEST_TURN: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProbeAnswer {
    pub server_id: DeviceId,
    pub term: Option<ServerTerm>,
    pub standing: ServerStanding,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderContact {
    pub server_id: DeviceId,
    pub silence: Duration,
}

#[derive(Clone, Copy, Debug)]
pub struct KeeperObservation<'observation> {
    pub group: &'observation ServerGroup,
    pub own_server_id: &'observation DeviceId,
    pub standing: ServerStanding,
    pub known_term: Option<&'observation ServerTerm>,
    pub probes: &'observation [ProbeAnswer],
    pub is_refused: bool,
    pub last_contact: Option<&'observation LeaderContact>,
    pub takeover_after: Duration,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeeperAction {
    KeepGoing,
    Follow(DeviceId),
    StepDown(DeviceId),
    Resume,
    TakeOver { number: u64 },
}

#[must_use]
pub fn decide_keeper_action(
    observation: &KeeperObservation<'_>,
) -> KeeperAction {
    let remembered_term = choose_highest(
        observation.group.term.as_ref(),
        observation.known_term,
    );
    let probed_term = find_higher_term(
        remembered_term,
        observation.own_server_id,
        observation.probes,
    );
    let Some(leader_term) = choose_highest(remembered_term, probed_term)
    else {
        return KeeperAction::KeepGoing;
    };
    let leader = &leader_term.server_id;
    let is_own_term = leader == observation.own_server_id;
    match observation.standing {
        ServerStanding::Active if is_own_term => KeeperAction::KeepGoing,
        ServerStanding::Active => KeeperAction::StepDown(leader.clone()),
        ServerStanding::Backup if is_own_term && observation.is_refused => {
            KeeperAction::KeepGoing
        }
        ServerStanding::Backup if is_own_term => KeeperAction::Resume,
        ServerStanding::Backup => {
            decide_backup_action(observation, leader_term)
        }
    }
}

#[must_use]
pub fn offer_takeover(observation: &KeeperObservation<'_>) -> Option<u64> {
    observation.group.find_member(observation.own_server_id)?;
    let needs_question = match decide_keeper_action(observation) {
        KeeperAction::Follow(leader) => is_out_of_reach(observation, &leader),
        KeeperAction::KeepGoing => {
            observation.standing == ServerStanding::Backup
                && observation.is_refused
        }
        _ => false,
    };
    needs_question
        .then(|| find_highest_term_number(observation).saturating_add(1))
}

fn is_out_of_reach(
    observation: &KeeperObservation<'_>,
    leader: &DeviceId,
) -> bool {
    let has_reached_leader = observation
        .last_contact
        .is_some_and(|contact| &contact.server_id == leader);
    !has_reached_leader && !is_answering_as_active(observation.probes, leader)
}

fn find_highest_term_number(observation: &KeeperObservation<'_>) -> u64 {
    let probed_terms = observation
        .probes
        .iter()
        .filter_map(|probe| probe.term.as_ref());
    let known_terms = observation
        .group
        .term
        .iter()
        .chain(observation.known_term)
        .chain(probed_terms);
    known_terms
        .map(|term| term.number)
        .max()
        .unwrap_or_default()
}

pub(crate) fn is_answering_as_active(
    probes: &[ProbeAnswer],
    leader: &DeviceId,
) -> bool {
    probes.iter().any(|probe| {
        &probe.server_id == leader && probe.standing == ServerStanding::Active
    })
}

fn decide_backup_action(
    observation: &KeeperObservation<'_>,
    leader_term: &ServerTerm,
) -> KeeperAction {
    let leader = &leader_term.server_id;
    let is_leader_answering =
        is_answering_as_active(observation.probes, leader);
    if !is_leader_answering && has_waited_for_its_turn(observation, leader) {
        let number = leader_term.number.saturating_add(1);
        return KeeperAction::TakeOver { number };
    }
    KeeperAction::Follow(leader.clone())
}

fn choose_highest<'term>(
    first: Option<&'term ServerTerm>,
    second: Option<&'term ServerTerm>,
) -> Option<&'term ServerTerm> {
    match (first, second) {
        (Some(first), Some(second)) if second.outranks(first) => Some(second),
        (None, second) => second,
        (first, _) => first,
    }
}

fn find_higher_term<'probes>(
    own_term: Option<&ServerTerm>,
    own_server_id: &DeviceId,
    probes: &'probes [ProbeAnswer],
) -> Option<&'probes ServerTerm> {
    let mut highest: Option<&ServerTerm> = None;
    for probe in probes {
        let Some(seen) = probe.term.as_ref() else {
            continue;
        };
        let names_another_server = &seen.server_id != own_server_id;
        let outranks_own = own_term.is_none_or(|own| seen.outranks(own));
        let outranks_highest = highest.is_none_or(|best| seen.outranks(best));
        if names_another_server && outranks_own && outranks_highest {
            highest = Some(seen);
        }
    }
    highest
}

fn has_waited_for_its_turn(
    observation: &KeeperObservation<'_>,
    active_server_id: &DeviceId,
) -> bool {
    let position = observation
        .group
        .takeover_position(observation.own_server_id, active_server_id);
    let Some(position) = position else {
        return false;
    };
    let turns_before =
        u32::try_from(position.saturating_sub(1)).unwrap_or(u32::MAX);
    let turn = observation.takeover_after.max(SHORTEST_TURN);
    let longest_silence = observation
        .takeover_after
        .saturating_add(turn.saturating_mul(turns_before));
    observation.last_contact.is_some_and(|contact| {
        &contact.server_id == active_server_id
            && contact.silence >= longest_silence
    })
}
