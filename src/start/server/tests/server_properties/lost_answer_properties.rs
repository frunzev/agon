use agon_modules::tasks::{
    ClaimRequest, HeartbeatRequest, RUNNER_CLAIM, RUNNER_HEARTBEAT,
    RunAssignment, RunEvent, StepInWork, digest_run_token,
};
use agon_shared::encryption::{DeviceIdentity, RequestHeaderValues};
use axum::http::{Method, StatusCode};
use chrono::TimeDelta;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::server_properties::claim_fixtures::{
    claim_beside, list_held_steps, queue_runs_for_runner,
};
use crate::support::server_properties::deletion_fixtures::cancel_run;
use crate::support::server_properties::fixtures::{
    Account, heartbeat_with, send_heartbeat,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{
    TestServer, block_on, encode_json, sign_headers,
};

const LOST_ANSWER_CASES: u32 = 16;
const RUNNER_SLOTS: u32 = 3;
const QUEUED_RUN_COUNT: usize = 5;
const MOST_MOMENTS: usize = 14;
const MOMENT_SECONDS: i64 = 1;

#[derive(Clone, Copy, Debug)]
enum Moment {
    ClaimAnswered,
    AnswerLost,
    ClaimHeldUp,
    HeartbeatHeldUp,
    HeldUpRequestsArrive,
    HeartbeatSent,
    StepEnded { chosen_agent: Index },
    TaskStopped { chosen_agent: Index },
    RunnerRestarted,
}

fn any_moment() -> impl Strategy<Value = Moment> {
    let ended_step = any::<Index>()
        .prop_map(|chosen_agent| Moment::StepEnded { chosen_agent });
    let stopped_task = any::<Index>()
        .prop_map(|chosen_agent| Moment::TaskStopped { chosen_agent });
    prop_oneof![
        4 => Just(Moment::ClaimAnswered),
        2 => Just(Moment::AnswerLost),
        2 => Just(Moment::ClaimHeldUp),
        2 => Just(Moment::HeartbeatHeldUp),
        2 => Just(Moment::HeldUpRequestsArrive),
        2 => Just(Moment::HeartbeatSent),
        2 => ended_step,
        1 => stopped_task,
        1 => Just(Moment::RunnerRestarted),
    ]
}

#[derive(Debug)]
struct HeldUpRequest {
    path: &'static str,
    body: Vec<u8>,
    header_values: RequestHeaderValues,
}

#[derive(Debug)]
struct RunnerAtWork {
    test: TestServer,
    account: Account,
    runner: DeviceIdentity,
    working_agents: Vec<RunAssignment>,
    held_up_requests: Vec<HeldUpRequest>,
}

impl RunnerAtWork {
    async fn start() -> Self {
        let test = TestServer::start();
        let (account, runner) =
            queue_runs_for_runner(&test, RUNNER_SLOTS, QUEUED_RUN_COUNT).await;
        Self {
            test,
            account,
            runner,
            working_agents: Vec::new(),
            held_up_requests: Vec::new(),
        }
    }

    fn list_steps_in_work(&self) -> Vec<StepInWork> {
        let mut steps_in_work = Vec::new();
        for assignment in &self.working_agents {
            steps_in_work.push(assignment.step_in_work());
        }
        steps_in_work.sort_by_key(|step| step.run_id);
        steps_in_work
    }

    fn count_busy_slots(&self) -> u32 {
        u32::try_from(self.working_agents.len()).expect("few agents work")
    }

    fn take_agent(&mut self, chosen_agent: Index) -> Option<RunAssignment> {
        if self.working_agents.is_empty() {
            return None;
        }
        let position = chosen_agent.index(self.working_agents.len());
        Some(self.working_agents.remove(position))
    }

    async fn live_through(&mut self, moment: Moment) {
        self.test.clock.advance(TimeDelta::seconds(MOMENT_SECONDS));
        let has_free_slot = self.count_busy_slots() < RUNNER_SLOTS;
        match moment {
            Moment::ClaimAnswered if has_free_slot => self.claim().await,
            Moment::AnswerLost if has_free_slot => self.lose_answer().await,
            Moment::ClaimHeldUp if has_free_slot => self.hold_up_claim(),
            Moment::ClaimAnswered
            | Moment::AnswerLost
            | Moment::ClaimHeldUp => {}
            Moment::HeartbeatHeldUp => self.hold_up_heartbeat(),
            Moment::HeldUpRequestsArrive => {
                self.deliver_held_up_requests().await;
            }
            Moment::HeartbeatSent => self.send_heartbeat().await,
            Moment::StepEnded { chosen_agent } => {
                self.end_step(chosen_agent).await;
            }
            Moment::TaskStopped { chosen_agent } => {
                self.stop_task(chosen_agent).await;
            }
            Moment::RunnerRestarted => self.working_agents.clear(),
        }
        self.check_every_agent_kept_its_step();
    }

    async fn claim(&mut self) {
        let steps_in_work = self.list_steps_in_work();
        let answer =
            claim_beside(&self.test, &self.runner, &steps_in_work).await;
        self.working_agents.extend(answer.assignment);

        let held_steps = list_held_steps(&self.test, &self.runner);
        assert_eq!(held_steps, self.list_steps_in_work());
    }

    async fn lose_answer(&self) {
        let steps_in_work = self.list_steps_in_work();
        claim_beside(&self.test, &self.runner, &steps_in_work).await;
    }

    fn hold_up_claim(&mut self) {
        let claim = ClaimRequest {
            steps_in_work: self.list_steps_in_work(),
        };
        self.hold_up(RUNNER_CLAIM, encode_json(&claim));
    }

    fn hold_up_heartbeat(&mut self) {
        let heartbeat = self.describe_heartbeat();
        self.hold_up(RUNNER_HEARTBEAT, encode_json(&heartbeat));
    }

    fn hold_up(&mut self, path: &'static str, body: Vec<u8>) {
        let signed_at = self.test.now();
        let header_values =
            sign_headers(&self.runner, &Method::POST, path, &body, signed_at);
        self.held_up_requests.push(HeldUpRequest {
            path,
            body,
            header_values,
        });
    }

    async fn deliver_held_up_requests(&mut self) {
        for request in self.held_up_requests.drain(..) {
            let answer = self
                .test
                .send_with_headers(
                    Method::POST,
                    request.path,
                    request.body,
                    &request.header_values,
                )
                .await;
            assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
        }
    }

    fn describe_heartbeat(&self) -> HeartbeatRequest {
        heartbeat_with(&[], RUNNER_SLOTS, self.count_busy_slots())
    }

    async fn send_heartbeat(&self) {
        let heartbeat = self.describe_heartbeat();
        send_heartbeat(&self.test, &self.runner, &heartbeat).await;
    }

    async fn end_step(&mut self, chosen_agent: Index) {
        let Some(ended) = self.take_agent(chosen_agent) else {
            return;
        };
        let events = vec![RunEvent::Finished];
        let (status, _run) =
            post_events(&self.test, &self.runner, &ended.run, events).await;
        assert_eq!(status, StatusCode::OK);
    }

    async fn stop_task(&mut self, chosen_agent: Index) {
        if let Some(stopped) = self.take_agent(chosen_agent) {
            cancel_run(&self.test, &self.account, &stopped.run).await;
        }
    }

    fn check_every_agent_kept_its_step(&self) {
        let state = read_state(&self.test);
        for assignment in &self.working_agents {
            let run_tokens = &state.runs[&assignment.run.id].run_tokens;
            let stored_token = run_tokens.get(&assignment.step_name);
            let stored_digest = stored_token.map(|token| &token.digest);
            let own_token = assignment.run_token.as_deref();
            let own_digest = own_token.map(digest_run_token);
            assert_eq!(stored_digest, own_digest.as_ref());
        }
    }
}

async fn live_through_all(moments: Vec<Moment>) {
    let mut runner_at_work = RunnerAtWork::start().await;
    for moment in moments {
        runner_at_work.live_through(moment).await;
    }
    runner_at_work.live_through(Moment::ClaimAnswered).await;
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOST_ANSWER_CASES))]

    #[test]
    fn test_requeue_steps_missing_in_property_each_held_step_has_one_agent(
        moments in vec(any_moment(), 1..=MOST_MOMENTS),
    ) {
        block_on(live_through_all(moments));
    }

    #[test]
    fn test_requeue_steps_missing_in_property_a_late_request_takes_no_step(
        earlier_claim_count in 0_usize..2,
        later_claim_count in 1_usize..3,
    ) {
        for held_up in [Moment::ClaimHeldUp, Moment::HeartbeatHeldUp] {
            let mut moments =
                vec![Moment::ClaimAnswered; earlier_claim_count];
            moments.push(held_up);
            moments.extend(vec![Moment::ClaimAnswered; later_claim_count]);
            moments.push(Moment::HeldUpRequestsArrive);

            block_on(live_through_all(moments));
        }
    }
}
