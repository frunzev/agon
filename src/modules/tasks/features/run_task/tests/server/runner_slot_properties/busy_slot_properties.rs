use agon_modules::tasks::TaskStart;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::run_task::server::runner_slot_properties::runner_slot_desk::{
    claim_counting_work, offer_busy_slots, open_slot_desk, read_slot_runner,
    report_busy_slots,
};
use crate::support::server_properties::claim_fixtures::{
    claim, claim_beside, list_held_steps,
};
use crate::support::server_properties::fixtures::{save_task, workspace_task};
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASE_COUNT: u32 = 6;

fn claim_and_read_busy_slots(
    slots_total: u32,
    slots_busy: u32,
    run_count: usize,
    claim_count: usize,
) -> (u32, u32) {
    let test = TestServer::start();
    block_on(async {
        let desk =
            open_slot_desk(&test, slots_total, slots_busy, run_count).await;
        let mut claimed_count = 0_u32;
        for _claim in 0..claim_count {
            claimed_count += claim_counting_work(&test, &desk).await;
        }
        let runner = read_slot_runner(&test, &desk).await;
        (claimed_count, runner.slots_busy)
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASE_COUNT))]

    #[test]
    fn test_claim_next_run_property_full_runner_gets_no_work(
        slots_total in 0_u32..4,
        run_count in 1_usize..5,
        claim_count in 1_usize..5,
    ) {
        let (claimed_count, final_busy) = claim_and_read_busy_slots(
            slots_total,
            slots_total,
            run_count,
            claim_count,
        );

        prop_assert_eq!(claimed_count, 0);
        prop_assert_eq!(final_busy, slots_total);
    }

    #[test]
    fn test_receive_heartbeat_property_rejects_more_busy_than_total(
        slots_total in 0_u32..4,
        extra_busy in 1_u32..4,
    ) {
        let test = TestServer::start();
        let (status, kept_busy) = block_on(async {
            let desk = open_slot_desk(&test, slots_total, 0, 0).await;
            let response = offer_busy_slots(
                &test,
                &desk.runner,
                slots_total,
                slots_total + extra_busy,
            )
            .await;
            let runner = read_slot_runner(&test, &desk).await;
            (response.status, runner.slots_busy)
        });

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(kept_busy, 0);
    }

    #[test]
    fn test_claim_next_run_property_a_chat_never_waits_for_a_slot(
        slots_total in 1_u32..4,
        run_count in 0_usize..4,
        chat_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let (chat_claims, later_claim, busy_slots) = block_on(async {
            let desk =
                open_slot_desk(&test, slots_total, slots_total, run_count)
                    .await;
            for _position in 0..chat_count {
                let chat = workspace_task(desk.account.workspace_id);
                save_task(&test, &desk.account, chat, TaskStart::Now).await;
            }
            let mut chat_claims = Vec::new();
            for _position in 0..chat_count {
                chat_claims.push(claim(&test, &desk.runner).await.assignment);
            }
            let later_claim = claim(&test, &desk.runner).await.assignment;
            let runner = read_slot_runner(&test, &desk).await;
            (chat_claims, later_claim, runner.slots_busy)
        });

        for assignment in chat_claims {
            let is_chat = assignment.is_some_and(|given| given.project.is_none());
            prop_assert!(is_chat);
        }
        prop_assert!(later_claim.is_none());
        prop_assert_eq!(busy_slots, slots_total);
    }

    #[test]
    fn test_claim_next_run_property_what_a_runner_works_on_fills_its_slots(
        slots_total in 2_u32..5,
        reported_busy_seed in 1_u32..4,
    ) {
        let test = TestServer::start();
        let later_claim = block_on(async {
            let run_count = slots_total as usize + 1;
            let desk = open_slot_desk(&test, slots_total, 0, run_count).await;
            for _slot in 0..slots_total {
                claim(&test, &desk.runner).await;
            }
            let held_steps = list_held_steps(&test, &desk.runner);
            let outdated_busy = reported_busy_seed.min(slots_total - 1);
            report_busy_slots(
                &test, &desk.runner, slots_total, outdated_busy,
            ).await;
            claim_beside(&test, &desk.runner, &held_steps).await
        });

        prop_assert!(later_claim.assignment.is_none());
    }
}
