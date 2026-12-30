use agon_modules::tasks::{ApprovalAction, ApprovalRequest};
use proptest::prelude::*;

use crate::support::approval_and_forget_properties::unreadable_approval_desk::{
    check_listings, list_approvals, propose_unreadably, unreadable_texts,
};
use crate::support::command_handler_properties::handler_desk::list_object_keys;
use crate::support::property_failure::fail;
use crate::support::runner_access::ClaimedRun;
use crate::support::server_access::use_server_at;

const LISTING_FIELDS: [&str; 2] = ["approvals", "waiting_count"];
const VIEW_FIELDS: [&str; 4] =
    ["approval", "description", "is_waiting", "skill_change"];
const MOST_REPEATED_PROPOSALS: usize = 3;

fn owned_texts(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn read_server_approvals(
    claimed: &ClaimedRun,
) -> Result<Vec<ApprovalRequest>, String> {
    let identity = claimed.prepared.device.load_identity()?;
    use_server_at(&claimed.prepared.server.address, async |server| {
        server.signed(&identity).list_approvals().await
    })
}

fn is_proposal_for(approval: &ApprovalRequest, skill_id: &str) -> bool {
    let ApprovalAction::ImproveSkill {
        skill_id: wanted, ..
    } = &approval.action
    else {
        return false;
    };
    wanted.0.to_string() == skill_id
}

#[test]
fn test_log_left_out_approval_property_the_reply_keeps_its_shape() {
    check_listings(&unreadable_texts(), |claimed, unreadable| {
        propose_unreadably(claimed, &unreadable).map_err(fail)?;

        let listing = list_approvals(claimed).map_err(fail)?;

        prop_assert_eq!(
            list_object_keys(&listing),
            owned_texts(&LISTING_FIELDS)
        );
        let views =
            listing["approvals"].as_array().cloned().unwrap_or_default();
        for view in &views {
            prop_assert_eq!(list_object_keys(view), owned_texts(&VIEW_FIELDS));
        }
        Ok(())
    });
}

#[test]
fn test_log_left_out_approval_property_every_listing_still_answers() {
    let cases = proptest::collection::vec(
        unreadable_texts(),
        1..=MOST_REPEATED_PROPOSALS,
    );
    check_listings(&cases, |claimed, unreadable_texts| {
        for unreadable in &unreadable_texts {
            propose_unreadably(claimed, unreadable).map_err(fail)?;

            let listing = list_approvals(claimed);

            prop_assert!(listing.is_ok(), "{:?}", listing);
        }
        Ok(())
    });
}

#[test]
fn test_log_left_out_approval_property_the_server_keeps_the_approval() {
    check_listings(&unreadable_texts(), |claimed, unreadable| {
        let skill_id =
            propose_unreadably(claimed, &unreadable).map_err(fail)?;

        list_approvals(claimed).map_err(fail)?;

        let kept = read_server_approvals(claimed).map_err(fail)?;
        let proposals: Vec<&ApprovalRequest> = kept
            .iter()
            .filter(|approval| is_proposal_for(approval, &skill_id))
            .collect();
        prop_assert_eq!(proposals.len(), 1);
        prop_assert!(proposals[0].decision.is_none());
        Ok(())
    });
}
