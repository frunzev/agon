use std::net::SocketAddr;

use agon_modules::devices::{Letter, PeerError, SendTime};

use crate::link::doorkeeper_properties::station::{
    MINUTE, SECOND, Station, any_place, any_start, any_two_secrets, pair,
    read_out,
};
use crate::link::machine_scenarios::{describe, draw};

#[derive(Debug)]
pub struct HeldBackGreeting {
    greeting: Letter,
    home: Station,
    listener_place: SocketAddr,
    written_at: SendTime,
}

impl HeldBackGreeting {
    pub fn record() -> Result<Self, String> {
        let [laptop_secret, home_secret] = draw(any_two_secrets())?;
        let home_place = draw(any_place())?;
        let written_at = draw(any_start())?;
        let mut laptop = Station::new(&laptop_secret, draw(any_place())?);
        let mut home = Station::new(&home_secret, home_place);
        let mut same_home = Station::new(&home_secret, home_place);
        pair(&mut laptop, &mut home).map_err(describe)?;
        same_home
            .doorkeeper
            .remember(&laptop.address)
            .map_err(describe)?;

        let greeting = laptop.greet(&home, written_at).map_err(describe)?;
        let soon = written_at + SECOND;
        let answers = read_out(&greeting, laptop.place, &mut same_home, soon)
            .map_err(describe)?;
        if answers.is_empty() {
            return Err("even the machine itself got no answer".to_owned());
        }
        Ok(Self {
            greeting,
            home,
            listener_place: draw(any_place())?,
            written_at,
        })
    }

    pub fn send_after(
        &mut self,
        minutes: SendTime,
    ) -> Result<Vec<Letter>, PeerError> {
        let now = self.written_at + minutes * MINUTE;
        let from = self.listener_place;
        read_out(&self.greeting, from, &mut self.home, now)
    }
}
