use std::time::{Duration, Instant};

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{select, subsequence};
use serde_json::json;

use crate::support::requirements::agent_starts::find_only_living_agent;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CHANGE_REQUEST_FILE_NAME, CLAIM_LIMIT, let_agent_change_file,
};
use crate::support::requirements::listed_runners::list_runners;
use crate::support::requirements::place_change_steps::offer_places;
use crate::support::requirements::runner_quit_steps::{
    ensure_no_agent_lasts, start_agent_in,
};
use crate::support::requirements::runner_restart_steps::wait_for_more_agent_starts;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::unfinished_work_checks::check_agent_started_with_change;
use crate::support::waiting::wait_for;

const CHANGE_CASES: u32 = 1;
const MOST_EARLIER_CHOICES: usize = 2;
const COMMAND_LIMIT: Duration = Duration::from_secs(5);
const PLACES: [&str; 2] = ["container", "local_process"];
const RUNNER_NAME: &str = "office-pc";
const TASK_TITLE: &str = "Fix login";
const WRITTEN_CHANGE: (&str, &str) = ("src/login.rs", "work of the agent");

struct WorkingAgent {
    world: RunnersWorld,
    agent_key: String,
    place: &'static str,
}

impl WorkingAgent {
    fn start_in(place: &'static str) -> Result<Self, String> {
        let mut world = RunnersWorld::default();
        let step = start_agent_in(&mut world, place, RUNNER_NAME, TASK_TITLE)?;
        let agent_key = step.agent_key;

        let fleet = world.fleet()?;
        wait_for_more_agent_starts(fleet, &agent_key, 0)?;
        let file_name = CHANGE_REQUEST_FILE_NAME;
        let_agent_change_file(fleet, &agent_key, file_name, WRITTEN_CHANGE)?;
        Ok(Self {
            world,
            agent_key,
            place,
        })
    }

    fn choose_places(&mut self, places: &[&str]) -> Result<(), String> {
        let device_id = self.world.device_id_of(RUNNER_NAME)?;
        let fleet = self.world.fleet()?;

        let choice_began = Instant::now();
        offer_places(fleet, RUNNER_NAME, places)?;
        let waited = choice_began.elapsed();
        if waited > COMMAND_LIMIT {
            return Err(format!("the command stood still for {waited:?}"));
        }

        wait_for(CLAIM_LIMIT, "the runner to offer its places", || {
            find_only_living_agent(fleet.records_folder(), &self.agent_key)?;
            let is_offered = offers_exactly(fleet, &device_id, places)?;
            Ok(is_offered.then_some(()))
        })?;
        if places.contains(&self.place) {
            return Ok(());
        }
        ensure_no_agent_lasts(fleet, &self.agent_key)
    }

    fn check_goes_on_with_its_change(&mut self) -> Result<(), String> {
        let records = self.world.fleet()?.records_folder();
        let start = wait_for(CLAIM_LIMIT, "the agent to go on", || {
            find_only_living_agent(records, &self.agent_key)
        })?;
        check_agent_started_with_change(&start, WRITTEN_CHANGE)
    }
}

fn offers_exactly(
    fleet: &Fleet,
    device_id: &str,
    places: &[&str],
) -> Result<bool, String> {
    for entry in list_runners(fleet)? {
        let runner = &entry["runner"];
        if runner["device_id"] != device_id {
            continue;
        }
        let offers = runner["offers"].as_array().cloned().unwrap_or_default();
        let has_every_place =
            places.iter().all(|place| offers.contains(&json!(place)));
        return Ok(has_every_place && offers.len() == places.len());
    }
    Ok(false)
}

fn change_places_while_an_agent_works(
    agent_place: &'static str,
    earlier_choices: &[Vec<&'static str>],
) -> Result<(), String> {
    let mut agent = WorkingAgent::start_in(agent_place)?;
    for places in earlier_choices {
        agent.choose_places(places)?;
    }

    for other_place in PLACES {
        if other_place != agent_place {
            agent.choose_places(&[other_place])?;
        }
    }
    agent.choose_places(&PLACES)?;
    agent.check_goes_on_with_its_change()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_run_plan_property_one_agent_at_a_time_while_places_change(
        agent_place in select(PLACES.to_vec()),
        earlier_choices in vec(
            subsequence(PLACES.to_vec(), 1..=PLACES.len()),
            0..=MOST_EARLIER_CHOICES,
        ),
    ) {
        let outcome =
            change_places_while_an_agent_works(agent_place, &earlier_choices);
        prop_assert_eq!(outcome, Ok(()));
    }
}
