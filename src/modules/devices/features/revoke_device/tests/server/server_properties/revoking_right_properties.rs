use axum::http::StatusCode;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::server_properties::deletion_fixtures::create_workspace;
use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::helper_device::pair_client;
use crate::support::server_properties::placed_account::{
    FOUNDER, any_memberships, is_in_every_used_workspace, open_placed_account,
};
use crate::support::server_properties::removal_fixtures::try_to_revoke;
use crate::support::server_properties::test_client::{TestServer, block_on};

const REVOKING_CASES: u32 = 24;
const FIRST_CHAIN_SEED: u8 = 60;
const LONGEST_CHAIN: usize = 4;

fn opens_all_of(members: &[Vec<bool>], revoker: usize, target: usize) -> bool {
    if !members[target].contains(&true) {
        return is_in_every_used_workspace(members, revoker);
    }
    let mut places = members[target].iter().zip(&members[revoker]);
    places.all(|(is_target_in, is_revoker_in)| !is_target_in || *is_revoker_in)
}

const fn expect(is_allowed: bool) -> StatusCode {
    if is_allowed {
        return StatusCode::OK;
    }
    StatusCode::FORBIDDEN
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REVOKING_CASES))]

    #[test]
    fn test_revoke_device_property_needs_every_workspace_of_the_target(
        mut members in any_memberships(),
        picked_revoker in any::<Index>(),
        picked_target in any::<Index>(),
    ) {
        members[FOUNDER].fill(true);
        let revoker = picked_revoker.index(members.len());
        let target = picked_target.index(members.len());
        let has_let_in = revoker == FOUNDER;
        let is_allowed = revoker != target
            && (has_let_in || opens_all_of(&members, revoker, target));
        let test = TestServer::start();

        let answered = block_on(async {
            let placed = open_placed_account(&test, &members).await;
            let target = &placed.devices[target].owner;
            try_to_revoke(&test, &placed.devices[revoker], target).await
        });

        prop_assert_eq!(answered.status, expect(is_allowed), "{:?}", answered);
    }

    #[test]
    fn test_revoke_device_property_reaches_all_it_let_in_and_none_above(
        chain_length in 2..=LONGEST_CHAIN,
        picked_revoker in any::<Index>(),
        picked_target in any::<Index>(),
    ) {
        let revoker = picked_revoker.index(chain_length);
        let target = picked_target.index(chain_length);
        let test = TestServer::start();

        let answered = block_on(async {
            let mut chain = vec![create_account(&test).await];
            for seed in (FIRST_CHAIN_SEED..).take(chain_length - 1) {
                let approver = &chain[chain.len() - 1];
                let name = format!("link-{seed}");
                let let_in = pair_client(&test, approver, seed, &name).await;
                chain.push(let_in);
            }
            for (position, device) in chain.iter().enumerate() {
                let name = format!("own-{position}");
                create_workspace(&test, device, &name).await;
            }
            let target = &chain[target].owner;
            try_to_revoke(&test, &chain[revoker], target).await
        });

        prop_assert_eq!(
            answered.status,
            expect(revoker < target),
            "{:?}",
            answered,
        );
    }
}
