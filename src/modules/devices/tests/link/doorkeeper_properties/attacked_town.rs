use std::collections::BTreeSet;

use agon_modules::devices::{EndpointSecret, PeerError, SendTime};

use crate::link::doorkeeper_properties::post_town::{HOME, LAPTOP, PostTown};
use crate::link::doorkeeper_properties::station::{
    SECOND, any_place, any_start, any_two_secrets,
};
use crate::link::doorkeeper_properties::town_life::{
    PACKET_PAUSE, PACKETS_PER_CALL, any_gang, any_open_home, any_roads,
    build_town, restart,
};
use crate::link::machine_scenarios::{describe, draw};

const LARGEST_GANG: usize = 64;
const SETTLING_TIME: SendTime = 2 * SECOND;
const CALLS_AFTER_A_CHANGE: SendTime = 6;

#[derive(Debug)]
pub struct AttackedTown {
    town: PostTown,
    secrets: [EndpointSecret; 2],
    now: SendTime,
    changed_at: SendTime,
    said: BTreeSet<SendTime>,
}

impl AttackedTown {
    pub fn link_two(laptop_is_ahead: SendTime) -> Result<Self, String> {
        let secrets = draw(any_two_secrets())?;
        let laptop_home = draw(any_open_home())?;
        let home_place = draw(any_place())?;
        let roads = draw(any_roads())?;
        let start = draw(any_start())?;
        let mut town = build_town(&secrets, laptop_home, home_place, roads)
            .map_err(describe)?;
        town.residents[LAPTOP].ahead = laptop_is_ahead;

        let mut attacked = Self {
            town,
            secrets,
            now: start,
            changed_at: start,
            said: BTreeSet::new(),
        };
        attacked.talk_for(SETTLING_TIME).map_err(describe)?;
        attacked.said.clear();
        Ok(attacked)
    }

    pub fn gather_strangers(&mut self) -> Result<(), String> {
        self.town.gang = draw(any_gang(LARGEST_GANG))?;
        Ok(())
    }

    pub fn move_laptop(&mut self) -> Result<(), String> {
        let [place, inner_place] = draw(any_open_home())?;
        let laptop = &mut self.town.residents[LAPTOP];
        laptop.move_behind_translator(place, inner_place);
        self.changed_at = self.now;
        Ok(())
    }

    pub fn set_clock_right(&mut self) -> Result<(), PeerError> {
        self.town.residents[LAPTOP].ahead = 0;
        self.changed_at = self.now;
        restart(&mut self.town, LAPTOP, &self.secrets[LAPTOP], self.now)
    }

    pub fn talk_for(&mut self, duration: SendTime) -> Result<(), PeerError> {
        let end = self.now + duration;
        while self.now < end {
            self.town.deliver_until(self.now)?;
            self.call_after_a_change()?;
            self.town.talk(LAPTOP, self.now)?;
            self.town.talk(HOME, self.now)?;
            self.said.insert(self.now);
            self.now += PACKET_PAUSE;
        }
        Ok(())
    }

    fn call_after_a_change(&mut self) -> Result<(), PeerError> {
        let pauses = (self.now - self.changed_at) / PACKET_PAUSE;
        let is_calling = pauses < CALLS_AFTER_A_CHANGE * PACKETS_PER_CALL;
        if is_calling && pauses.is_multiple_of(PACKETS_PER_CALL) {
            self.town.call(LAPTOP, self.now)?;
        }
        Ok(())
    }

    pub fn forget_what_was_said(&mut self) {
        self.said.clear();
    }

    pub fn require_all_heard(&mut self, reader: usize) -> Result<(), String> {
        self.town.deliver_until(SendTime::MAX).map_err(describe)?;
        let unheard = self.town.list_unheard(reader, &self.said);
        if self.said.is_empty() || !unheard.is_empty() {
            return Err(format!(
                "{} of {} words were not heard",
                unheard.len(),
                self.said.len(),
            ));
        }
        Ok(())
    }
}
