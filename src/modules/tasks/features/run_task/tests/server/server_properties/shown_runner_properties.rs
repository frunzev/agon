use std::ops::Range;

use agon_modules::devices::{RUNNER_PRESENCE_TIMEOUT, report_machine_outages};
use agon_modules::tasks::{RUNNERS, Runner};
use agon_shared::changes::ChangeTopic;
use agon_shared::encryption::DeviceIdentity;
use chrono::{DateTime, TimeDelta, Utc};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::pair_runners;
use crate::support::server_properties::fixtures::{
    Account, create_account, heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::foreign_address_properties::switch_runner;
use crate::support::server_properties::saved_state::{
    list_topics_after, read_state,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const SHOWN_RUNNER_CASES: u32 = 16;
const RUNNER_COUNT: u8 = 2;
const RUNNER_SLOTS: u32 = 1;
const MOST_MOMENTS: usize = 14;
const LONGEST_PAUSE_SECONDS: i64 = 90;
const RUNNER_LIST_TOPICS: [ChangeTopic; 3] = [
    ChangeTopic::Runners,
    ChangeTopic::Devices,
    ChangeTopic::Workspaces,
];

#[derive(Clone, Copy, Debug)]
enum Moment {
    TimePassed {
        seconds: i64,
    },
    RunnerHeard {
        position: usize,
    },
    RunnerSwitched {
        position: usize,
        is_taking_runs: bool,
    },
    OutagesChecked,
    ServerRestarted,
}

fn any_position() -> Range<usize> {
    0..usize::from(RUNNER_COUNT)
}

fn any_moment() -> impl Strategy<Value = Moment> {
    let time_passed = (1..=LONGEST_PAUSE_SECONDS)
        .prop_map(|seconds| Moment::TimePassed { seconds });
    let runner_heard =
        any_position().prop_map(|position| Moment::RunnerHeard { position });
    let runner_switched = (any_position(), any::<bool>()).prop_map(
        |(position, is_taking_runs)| Moment::RunnerSwitched {
            position,
            is_taking_runs,
        },
    );
    prop_oneof![
        2 => time_passed,
        2 => runner_heard,
        1 => runner_switched,
        2 => Just(Moment::OutagesChecked),
        1 => Just(Moment::ServerRestarted),
    ]
}

#[derive(Debug)]
struct PairedRunner {
    identity: DeviceIdentity,
    heard_since_start: Option<DateTime<Utc>>,
}

#[derive(Debug)]
struct OpenApp {
    test: TestServer,
    account: Account,
    runners: Vec<PairedRunner>,
    server_started_at: DateTime<Utc>,
    shown_runners: Vec<Runner>,
    read_sequence: u64,
}

impl OpenApp {
    async fn open() -> Self {
        let test = TestServer::start();
        let account = create_account(&test).await;
        let identities =
            pair_runners(&test, &account, RUNNER_COUNT, RUNNER_SLOTS).await;
        let started_at = test.now();
        let mut runners = Vec::new();
        for identity in identities {
            runners.push(PairedRunner {
                identity,
                heard_since_start: Some(started_at),
            });
        }

        let mut app = Self {
            test,
            account,
            runners,
            server_started_at: started_at,
            shown_runners: Vec::new(),
            read_sequence: 0,
        };
        app.follow_notices().await;
        app
    }

    async fn list_runners(&self) -> Vec<Runner> {
        self.test.get(&self.account.owner, RUNNERS).await.json()
    }

    async fn follow_notices(&mut self) {
        let topics = list_topics_after(&self.test, self.read_sequence);
        self.read_sequence = read_state(&self.test).latest_sequence;
        let is_list_changed = topics
            .iter()
            .any(|topic| RUNNER_LIST_TOPICS.contains(topic));
        if is_list_changed {
            self.shown_runners = self.list_runners().await;
        }
    }

    async fn live_through(&mut self, moment: Moment) {
        match moment {
            Moment::TimePassed { seconds } => {
                self.test.clock.advance(TimeDelta::seconds(seconds));
            }
            Moment::RunnerHeard { position } => {
                self.hear_runner(position).await;
            }
            Moment::RunnerSwitched {
                position,
                is_taking_runs,
            } => self.switch_runner_at(position, is_taking_runs).await,
            Moment::OutagesChecked => self.check_outages().await,
            Moment::ServerRestarted => self.restart_server(),
        }

        self.follow_notices().await;
        assert_eq!(self.shown_runners, self.list_runners().await);
    }

    async fn hear_runner(&mut self, position: usize) {
        let runner = &mut self.runners[position];
        let heartbeat = heartbeat_with(&[], RUNNER_SLOTS, 0);
        send_heartbeat(&self.test, &runner.identity, &heartbeat).await;
        runner.heard_since_start = Some(self.test.now());
    }

    async fn switch_runner_at(&self, position: usize, is_taking_runs: bool) {
        let owner = &self.account.owner;
        let runner_id = self.runners[position].identity.device_id();
        let answer =
            switch_runner(&self.test, owner, &runner_id, is_taking_runs).await;
        let switched: Runner = answer.json();
        assert!(self.list_runners().await.contains(&switched));
    }

    async fn check_outages(&self) {
        report_machine_outages(&self.test.server, self.server_started_at)
            .expect("the outages are reported");

        let listed_runners = self.list_runners().await;
        for runner in &self.runners {
            let runner_id = runner.identity.device_id();
            let listed = listed_runners
                .iter()
                .find(|listed| listed.device_id == runner_id)
                .expect("the runner is listed");
            let last_sign =
                runner.heard_since_start.unwrap_or(self.server_started_at);
            let is_silent =
                self.test.now() - last_sign > RUNNER_PRESENCE_TIMEOUT;
            if is_silent || runner.heard_since_start.is_some() {
                assert_eq!(listed.online, !is_silent);
            }
        }
    }

    fn restart_server(&mut self) {
        self.test = self.test.restart();
        self.server_started_at = self.test.now();
        for runner in &mut self.runners {
            runner.heard_since_start = None;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SHOWN_RUNNER_CASES))]

    #[test]
    fn test_list_runners_property_every_change_of_it_is_told(
        moments in vec(any_moment(), 1..=MOST_MOMENTS),
    ) {
        block_on(async {
            let mut app = OpenApp::open().await;
            for moment in moments {
                app.live_through(moment).await;
            }
        });
    }
}
