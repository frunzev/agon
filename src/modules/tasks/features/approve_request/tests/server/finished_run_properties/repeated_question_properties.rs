use std::collections::BTreeMap;

use agon_modules::tasks::{
    APPROVALS, ApprovalRequest, CreateApprovalRequest, Run,
};
use agon_shared::ids::ApprovalId;
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::approve_request::server::finished_run_properties::approval_ending_support::{
    RunEnding, SUMMARY_PATTERN, choose_decision, end_run, list_approvals,
    list_open_requests, run_command_action,
};
use crate::support::server_properties::approval_decisions::send_decision;
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, start_claimed_run,
};
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const REPEATED_QUESTION_CASES: u32 = 16;
const QUESTION_COUNT: u128 = 2;
const MOST_MOMENTS: usize = 12;

#[derive(Clone, Copy, Debug)]
enum Moment {
    Asked {
        approval_id: ApprovalId,
    },
    Decided {
        approval_id: ApprovalId,
        is_approved: bool,
    },
    QuestionsLost,
    WorkStopped,
}

#[derive(Clone, Copy, Debug)]
enum Difference {
    Runner,
    Run,
    Action,
}

fn any_question() -> impl Strategy<Value = ApprovalId> {
    (1..=QUESTION_COUNT).prop_map(|number| ApprovalId(Uuid::from_u128(number)))
}

fn any_moment() -> impl Strategy<Value = Moment> {
    let asked =
        any_question().prop_map(|approval_id| Moment::Asked { approval_id });
    let decided = (any_question(), any::<bool>()).prop_map(
        |(approval_id, is_approved)| Moment::Decided {
            approval_id,
            is_approved,
        },
    );
    prop_oneof![
        6 => asked,
        3 => decided,
        2 => Just(Moment::QuestionsLost),
        1 => Just(Moment::WorkStopped),
    ]
}

fn any_difference() -> impl Strategy<Value = Difference> {
    prop_oneof![
        Just(Difference::Runner),
        Just(Difference::Run),
        Just(Difference::Action),
    ]
}

fn build_question(
    approval_id: ApprovalId,
    run: &Run,
    summary: &str,
) -> CreateApprovalRequest {
    CreateApprovalRequest {
        id: Some(approval_id),
        run_id: Some(run.id),
        action: run_command_action(summary),
    }
}

#[derive(Debug)]
struct AskingAgent {
    test: TestServer,
    claimed: ClaimedRun,
    summary: String,
    known_approvals: BTreeMap<ApprovalId, ApprovalRequest>,
    is_stopped: bool,
}

impl AskingAgent {
    async fn start(summary: String) -> Self {
        let test = TestServer::start();
        let claimed = start_claimed_run(&test).await;
        Self {
            test,
            claimed,
            summary,
            known_approvals: BTreeMap::new(),
            is_stopped: false,
        }
    }

    async fn live_through(&mut self, moment: Moment) {
        match moment {
            Moment::Asked { approval_id } => self.ask(approval_id).await,
            Moment::Decided {
                approval_id,
                is_approved,
            } => self.decide(approval_id, is_approved).await,
            Moment::QuestionsLost => self.lose_questions(),
            Moment::WorkStopped if self.is_stopped => {}
            Moment::WorkStopped => self.stop_work().await,
        }
        self.check_what_the_person_sees().await;
    }

    async fn ask(&mut self, approval_id: ApprovalId) {
        let ClaimedRun { holder, run, .. } = &self.claimed;
        let question = build_question(approval_id, run, &self.summary);
        let answer = self.test.post(holder, APPROVALS, &question).await;
        assert_eq!(answer.status, StatusCode::CREATED, "{answer:?}");

        let approval: ApprovalRequest = answer.json();
        if let Some(known_approval) = self.known_approvals.get(&approval_id) {
            assert_eq!(approval, *known_approval);
            return;
        }
        assert_eq!(approval.id, approval_id);
        assert_eq!(approval.decision, None);
        self.known_approvals.insert(approval_id, approval);
    }

    async fn decide(&mut self, approval_id: ApprovalId, is_approved: bool) {
        let Some(approval) = self.known_approvals.get_mut(&approval_id) else {
            return;
        };
        if !approval.is_waiting() {
            return;
        }
        let decision = choose_decision(is_approved);
        let owner = &self.claimed.account.owner;
        let answer =
            send_decision(&self.test, owner, approval, decision).await;
        assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
        *approval = answer.json();
    }

    fn lose_questions(&mut self) {
        self.known_approvals.clear();
        self.test = restart_after_change(&self.test, |state| {
            state.approvals.clear();
        });
    }

    async fn stop_work(&mut self) {
        end_run(&self.test, &self.claimed, RunEnding::Cancelled).await;
        self.is_stopped = true;
        for approval in self.known_approvals.values_mut() {
            approval.is_withdrawn = approval.is_waiting();
        }
    }

    async fn check_what_the_person_sees(&self) {
        let owner = &self.claimed.account.owner;
        let listed_approvals = list_approvals(&self.test, owner).await;
        let known_approvals: Vec<ApprovalRequest> =
            self.known_approvals.values().cloned().collect();
        assert_eq!(listed_approvals, known_approvals);

        if self.is_stopped {
            let open_requests = list_open_requests(&self.test, owner).await;
            assert!(open_requests.is_empty(), "{open_requests:?}");
        }
    }
}

async fn live_through_all(summary: String, moments: Vec<Moment>) {
    let mut agent = AskingAgent::start(summary).await;
    for moment in moments {
        agent.live_through(moment).await;
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPEATED_QUESTION_CASES))]

    #[test]
    fn test_open_approval_property_the_person_sees_each_question_once(
        summary in SUMMARY_PATTERN,
        moments in vec(any_moment(), 1..=MOST_MOMENTS),
    ) {
        block_on(live_through_all(summary, moments));
    }

    #[test]
    fn test_open_approval_property_an_id_stays_with_its_question(
        approval_id in any_question(),
        summary in SUMMARY_PATTERN,
        other_summary in SUMMARY_PATTERN,
        difference in any_difference(),
    ) {
        prop_assume!(other_summary != summary);
        let test = TestServer::start();

        let (status, state_before, state_after) = block_on(async {
            let claimed = start_claimed_run(&test).await;
            let mut question =
                build_question(approval_id, &claimed.run, &summary);
            test.post(&claimed.holder, APPROVALS, &question).await;
            let state_before = read_state(&test);

            let mut runner = &claimed.holder;
            match difference {
                Difference::Runner => runner = &claimed.other,
                Difference::Run => question.run_id = None,
                Difference::Action => {
                    question.action = run_command_action(&other_summary);
                }
            }
            let answer = test.post(runner, APPROVALS, &question).await;
            (answer.status, state_before, read_state(&test))
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
        prop_assert_eq!(state_after, state_before);
    }
}
