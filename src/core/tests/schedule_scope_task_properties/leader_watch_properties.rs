use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::leader_watch::{LONGEST_WATCH_GAP, LeaderWatch};
use orchestration_core::server_keeping::LeaderContact;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::schedule_scope_task_properties::keeper_situation_support::server_name;
use crate::schedule_scope_task_properties::server_group_support::server;

const MOST_LOOKS: usize = 12;
const LONGEST_SLEEP_SECONDS: i64 = 30 * 24 * 60 * 60;

fn watched_steps() -> impl Strategy<Value = Vec<TimeDelta>> {
    let longest_step = LONGEST_WATCH_GAP.num_milliseconds();
    vec(
        (0..=longest_step).prop_map(TimeDelta::milliseconds),
        0..MOST_LOOKS,
    )
}

fn broken_step() -> impl Strategy<Value = TimeDelta> {
    let shortest_gap = LONGEST_WATCH_GAP.num_seconds() + 1;
    prop_oneof![
        (shortest_gap..LONGEST_SLEEP_SECONDS).prop_map(TimeDelta::seconds),
        (1..LONGEST_SLEEP_SECONDS).prop_map(|back| TimeDelta::seconds(-back)),
    ]
}

fn start() -> DateTime<Utc> {
    DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(LONGEST_SLEEP_SECONDS)
}

#[derive(Debug)]
struct ReachedWatch {
    watch: LeaderWatch,
    leader: &'static str,
    reached_at: DateTime<Utc>,
    now: DateTime<Utc>,
}

fn look_along(
    watch: &mut LeaderWatch,
    now: &mut DateTime<Utc>,
    steps: &[TimeDelta],
) {
    for step in steps {
        *now += *step;
        watch.look(*now);
    }
}

prop_compose! {
    fn reached_watch()(
        leader in server_name(),
        before in watched_steps(),
        after in watched_steps(),
    ) -> ReachedWatch {
        let mut now = start();
        let mut watch = LeaderWatch::begin(now);
        look_along(&mut watch, &mut now, &before);
        watch.reach(&server(leader), now);
        let reached_at = now;
        look_along(&mut watch, &mut now, &after);
        ReachedWatch { watch, leader, reached_at, now }
    }
}

proptest! {
    #[test]
    fn test_begin_property_no_app_server_counts_as_reached(
        steps in watched_steps(),
        last_step in broken_step(),
    ) {
        let mut now = start();
        let mut watch = LeaderWatch::begin(now);
        look_along(&mut watch, &mut now, &steps);

        prop_assert_eq!(watch.look(now), None);
        prop_assert_eq!(watch.look(now + last_step), None);
    }

    #[test]
    fn test_look_property_an_unbroken_watch_measures_the_whole_silence(
        mut reached in reached_watch(),
    ) {
        let contact = reached.watch.look(reached.now);

        let expected = LeaderContact {
            server_id: server(reached.leader),
            silence: (reached.now - reached.reached_at).to_std()?,
        };
        prop_assert_eq!(contact, Some(expected));
    }

    #[test]
    fn test_look_property_a_break_in_the_watch_forgets_the_contact(
        leader in server_name(),
        before in watched_steps(),
        break_step in broken_step(),
        after in watched_steps(),
    ) {
        let mut now = start();
        let mut watch = LeaderWatch::begin(now);
        watch.reach(&server(leader), now);
        look_along(&mut watch, &mut now, &before);
        now += break_step;

        let at_the_break = watch.look(now);
        look_along(&mut watch, &mut now, &after);

        prop_assert_eq!(at_the_break, None);
        prop_assert_eq!(watch.look(now), None);
    }

    #[test]
    fn test_reach_property_only_the_last_reached_server_counts(
        leaders in vec(server_name(), 1..MOST_LOOKS),
        break_step in broken_step(),
    ) {
        let mut now = start();
        let mut watch = LeaderWatch::begin(now);
        for leader in &leaders {
            now += break_step.abs();
            watch.reach(&server(leader), now);
        }

        let contact = watch.look(now);

        let reached = contact.map(|contact| contact.server_id);
        prop_assert_eq!(reached, leaders.last().map(|last| server(last)));
    }

    #[test]
    fn test_watched_for_property_an_unbroken_watch_is_counted_whole(
        reached in reached_watch(),
    ) {
        let watched_for = reached.watch.watched_for(reached.now);

        prop_assert_eq!(watched_for, (reached.now - start()).to_std()?);
    }

    #[test]
    fn test_watched_for_property_a_break_starts_the_watch_again(
        before in watched_steps(),
        break_step in broken_step(),
        after in watched_steps(),
    ) {
        let mut now = start();
        let mut watch = LeaderWatch::begin(now);
        look_along(&mut watch, &mut now, &before);
        now += break_step;
        watch.look(now);
        let started_again_at = now;
        look_along(&mut watch, &mut now, &after);

        let expected = (now - started_again_at).to_std()?;
        prop_assert_eq!(watch.watched_for(now), expected);
    }

    #[test]
    fn test_watched_for_property_a_clock_set_back_counts_nothing(
        steps in watched_steps(),
        back_seconds in 1..LONGEST_SLEEP_SECONDS,
    ) {
        let mut now = start();
        let mut watch = LeaderWatch::begin(now);
        look_along(&mut watch, &mut now, &steps);

        let before_the_watch = start() - TimeDelta::seconds(back_seconds);

        prop_assert_eq!(watch.watched_for(before_the_watch), Duration::ZERO);
    }
}
