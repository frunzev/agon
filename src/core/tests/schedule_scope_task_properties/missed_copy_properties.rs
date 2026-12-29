use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use orchestration_core::leader_watch::{LONGEST_WATCH_GAP, LeaderWatch};
use orchestration_core::server_group::ServerStanding;
use orchestration_core::server_keeping::{KeeperAction, ProbeAnswer};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::schedule_scope_task_properties::keeper_situation_support::{
    Situation, decide, offer,
};
use crate::schedule_scope_task_properties::server_group_support::{
    group_of, members_of, server, term,
};

const LEADER: &str = "a";
const BACKUP: &str = "b";
const OTHER_BACKUP: &str = "c";
const LEADER_TERM: u64 = 3;
const TAKEOVER_AFTER: Duration = Duration::from_secs(30);
const SHORTEST_WAIT_SECONDS: i64 = 30;
const MOST_ROUNDS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LeaderSign {
    Copy,
    AnswerWithoutCopy,
    FailedCopy,
    Silence,
}

type KeeperRound = (LeaderSign, TimeDelta);

#[derive(Debug)]
struct FollowedLeader {
    watch: LeaderWatch,
    last_sign: Option<(LeaderSign, DateTime<Utc>)>,
    now: DateTime<Utc>,
}

fn answer_of(name: &str, standing: ServerStanding) -> ProbeAnswer {
    ProbeAnswer {
        server_id: server(name),
        term: Some(term(LEADER_TERM, LEADER)),
        standing,
    }
}

fn keeper_rounds() -> impl Strategy<Value = Vec<KeeperRound>> {
    let sign = prop::sample::select(vec![
        LeaderSign::Copy,
        LeaderSign::AnswerWithoutCopy,
        LeaderSign::FailedCopy,
        LeaderSign::Silence,
    ]);
    let longest_step = LONGEST_WATCH_GAP.num_milliseconds();
    let step = (1..=longest_step).prop_map(TimeDelta::milliseconds);
    vec((sign, step), 0..MOST_ROUNDS)
}

fn takeover_waits() -> impl Strategy<Value = TimeDelta> {
    let longest_wait = LONGEST_WATCH_GAP.num_seconds();
    (SHORTEST_WAIT_SECONDS..=longest_wait).prop_map(TimeDelta::seconds)
}

fn follow(rounds: &[KeeperRound]) -> FollowedLeader {
    let leader = server(LEADER);
    let mut now = DateTime::<Utc>::UNIX_EPOCH;
    let mut watch = LeaderWatch::begin(now);
    let mut last_sign = None;
    for (sign, step) in rounds {
        now += *step;
        match sign {
            LeaderSign::Copy => watch.reach(&leader, now),
            LeaderSign::AnswerWithoutCopy => {
                let answer = answer_of(LEADER, ServerStanding::Active);
                watch.forget_outdated_copy(&leader, &[answer], now);
            }
            LeaderSign::FailedCopy => watch.forget_copy(now),
            LeaderSign::Silence => {
                watch.forget_outdated_copy(&leader, &[], now);
            }
        }
        if *sign != LeaderSign::Silence {
            last_sign = Some((*sign, now));
        }
        watch.look(now);
    }
    FollowedLeader {
        watch,
        last_sign,
        now,
    }
}

fn leader_is_off(followed: &mut FollowedLeader) -> Situation {
    let plan = vec![(LEADER, 0), (BACKUP, 1), (OTHER_BACKUP, 2)];
    Situation {
        group: group_of(Some(term(LEADER_TERM, LEADER)), members_of(&plan)),
        own_name: BACKUP,
        standing: ServerStanding::Backup,
        known_term: None,
        probes: Vec::new(),
        last_contact: followed.watch.look(followed.now),
        takeover_after: TAKEOVER_AFTER,
    }
}

proptest! {
    #[test]
    fn test_forget_outdated_copy_property_only_a_newest_copy_takes_over(
        rounds in keeper_rounds(),
    ) {
        let mut followed = follow(&rounds);
        let situation = leader_is_off(&mut followed);

        let action = decide(&situation);

        let copied_at = match followed.last_sign {
            Some((LeaderSign::Copy, copied_at)) => Some(copied_at),
            _ => None,
        };
        let has_waited = copied_at.is_some_and(|copied_at| {
            (followed.now - copied_at).to_std().unwrap_or_default()
                >= TAKEOVER_AFTER
        });
        let expected = if has_waited {
            KeeperAction::TakeOver { number: LEADER_TERM + 1 }
        } else {
            KeeperAction::Follow(server(LEADER))
        };
        prop_assert_eq!(action, expected);
    }

    #[test]
    fn test_forget_outdated_copy_property_an_older_copy_asks_after_the_wait(
        rounds in keeper_rounds(),
        missed_sign in prop::sample::select(vec![
            LeaderSign::AnswerWithoutCopy,
            LeaderSign::FailedCopy,
        ]),
        silences in vec(1..=LONGEST_WATCH_GAP.num_milliseconds(), 0..4),
    ) {
        let mut history = rounds;
        history.push((missed_sign, TimeDelta::seconds(1)));
        for silence in &silences {
            let step = TimeDelta::milliseconds(*silence);
            history.push((LeaderSign::Silence, step));
        }
        let silent_for = Duration::from_millis(
            silences.iter().sum::<i64>().unsigned_abs(),
        );

        let mut followed = follow(&history);
        let situation = leader_is_off(&mut followed);

        prop_assert_eq!(
            decide(&situation),
            KeeperAction::Follow(server(LEADER))
        );
        prop_assert_eq!(offer(&situation), Some(LEADER_TERM + 1));
        prop_assert_eq!(
            followed.watch.watched_for(followed.now),
            silent_for
        );
    }

    #[test]
    fn test_forget_copy_property_only_a_new_copy_gives_the_right_back(
        rounds in keeper_rounds(),
        silence in takeover_waits(),
    ) {
        let mut failed = rounds;
        failed.push((LeaderSign::FailedCopy, TimeDelta::seconds(1)));
        let mut mended = failed.clone();
        mended.push((LeaderSign::Copy, TimeDelta::seconds(1)));
        failed.push((LeaderSign::Silence, silence));
        mended.push((LeaderSign::Silence, silence));

        let after_failure = decide(&leader_is_off(&mut follow(&failed)));
        let after_copy = decide(&leader_is_off(&mut follow(&mended)));

        prop_assert_eq!(after_failure, KeeperAction::Follow(server(LEADER)));
        prop_assert_eq!(
            after_copy,
            KeeperAction::TakeOver { number: LEADER_TERM + 1 }
        );
    }

    #[test]
    fn test_forget_outdated_copy_property_only_the_active_leader_counts(
        rounds in keeper_rounds(),
        other_standing in prop::sample::select(vec![
            ServerStanding::Active,
            ServerStanding::Backup,
        ]),
    ) {
        let mut followed = follow(&rounds);
        let now = followed.now;
        let before = followed.watch.look(now);
        let answers = [
            answer_of(OTHER_BACKUP, other_standing),
            answer_of(LEADER, ServerStanding::Backup),
        ];

        followed
            .watch
            .forget_outdated_copy(&server(LEADER), &answers, now);

        prop_assert_eq!(followed.watch.look(now), before);
    }
}
