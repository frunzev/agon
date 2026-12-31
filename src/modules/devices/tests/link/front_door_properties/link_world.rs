use std::collections::BTreeMap;

use agon_modules::devices::{EndpointSecret, RunnerLink};

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::meeting::{
    Meeting, MeetingPlan, hold_meeting,
};
use crate::link::front_door_properties::relay_talks::BrokenTalk;
use crate::link::front_door_properties::shared_address::SharedAddress;
use crate::link::machine_scenarios::{describe, draw};

pub const WORD_PATTERN: &str = "[a-z]{12,40}";
const CALLER: usize = 0;
const LISTENER: usize = 1;

#[derive(Debug, Default)]
pub struct LinkWorld {
    pub roles: BTreeMap<String, usize>,
    pub plan: MeetingPlan,
    pub meeting: Option<Meeting>,
    pub words_told: Option<[[bool; 2]; 2]>,
    pub moved_link_kind: Option<RunnerLink>,
    pub shared_address: Option<SharedAddress>,
    pub is_stranger_answered: Option<bool>,
    pub broken_talk: Option<BrokenTalk>,
    pub silent_secrets: Vec<EndpointSecret>,
    pub is_heard_in_crowd: Option<bool>,
}

impl LinkWorld {
    pub fn meet(&mut self) -> Result<(), String> {
        if self.plan.words.is_empty() {
            self.plan.words.push(draw(WORD_PATTERN)?);
        }
        let secrets = [
            draw(any_secret())?,
            draw(any_secret())?,
            draw(any_secret())?,
        ];
        let meeting = hold_meeting(&self.plan, &secrets);
        self.meeting = Some(meeting.map_err(describe)?);
        Ok(())
    }

    pub fn meeting(&self) -> Result<&Meeting, String> {
        self.meeting.as_ref().ok_or("nobody connected".to_owned())
    }

    pub fn name_two(&mut self, caller: &str, listener: &str) {
        self.name_caller(caller);
        self.name_listener(listener);
    }

    pub fn name_caller(&mut self, name: &str) {
        self.roles.insert(name.to_owned(), CALLER);
    }

    pub fn name_listener(&mut self, name: &str) {
        self.roles.insert(name.to_owned(), LISTENER);
    }

    pub fn is_caller(&self, name: &str) -> Result<bool, String> {
        let role = self.roles.get(name);
        let role = role.ok_or_else(|| format!("nobody is called {name}"))?;
        Ok(*role == CALLER)
    }

    pub fn require_linked(&self) -> Result<RunnerLink, String> {
        let meeting = self.meeting()?;
        if meeting.heard_words != self.plan.words {
            return Err(format!("only {:?} was heard", meeting.heard_words));
        }
        meeting.link_kind.ok_or("nothing is linked".to_owned())
    }
}
