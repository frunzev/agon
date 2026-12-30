use agon_modules::agents::SaveSkillRequest;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::approval_and_forget_properties::unreadable_approval_desk::{
    FIRST_INSTRUCTIONS, ListingCheck, SUMMARY, check_listings, collect_side,
    count_waiting_views, create_asking_skill, find_views_of_skill,
    list_approvals, propose_readably, propose_unreadably, proposed_lines,
    seal_unreadably, unreadable_texts,
};
use crate::support::property_failure::fail;
use crate::support::runner_access::ClaimedRun;
use crate::support::server_access::use_server_at;
use crate::support::skill_and_signing_properties::unreadable_skill_desk::read_stored_skill;

const DEPLOY_TARGET_PATTERN: &str = "[a-z][a-z0-9-]{0,12}";

#[derive(Debug)]
struct MixedProposals {
    hidden_id: String,
    shown_id: String,
    shown_name: String,
    proposed: String,
    listing: Value,
}

fn check_mixed_proposals<Check>(check: Check)
where
    Check: Fn(&MixedProposals) -> ListingCheck,
{
    let cases = (unreadable_texts(), proposed_lines());
    check_listings(&cases, |claimed, (unreadable, proposed)| {
        let hidden_id =
            propose_unreadably(claimed, &unreadable).map_err(fail)?;
        let (shown_id, shown_name) =
            create_asking_skill(claimed, FIRST_INSTRUCTIONS).map_err(fail)?;
        propose_readably(claimed, &shown_id, SUMMARY, &proposed)
            .map_err(fail)?;
        let listing = list_approvals(claimed).map_err(fail)?;
        check(&MixedProposals {
            hidden_id,
            shown_id,
            shown_name,
            proposed,
            listing,
        })
    });
}

fn replace_stored_instructions(
    claimed: &ClaimedRun,
    skill_id: &str,
    sealed_instructions: &str,
) -> Result<(), String> {
    let stored = read_stored_skill(claimed, skill_id)?;
    let mut skill = stored.ok_or("the skill is not stored")?;
    sealed_instructions.clone_into(&mut skill.instructions);
    let identity = claimed.prepared.device.load_identity()?;
    use_server_at(&claimed.prepared.server.address, async |server| {
        let client = server.signed(&identity);
        let request = SaveSkillRequest {
            skill: skill.clone(),
        };
        client.update_skill(skill.id, &request).await
    })?;
    Ok(())
}

fn split_lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

#[test]
fn test_build_approvals_view_property_an_unreadable_proposal_is_left_out() {
    check_listings(&unreadable_texts(), |claimed, unreadable| {
        let skill_id =
            propose_unreadably(claimed, &unreadable).map_err(fail)?;

        let listing = list_approvals(claimed).map_err(fail)?;

        prop_assert!(find_views_of_skill(&listing, &skill_id).is_empty());
        Ok(())
    });
}

#[test]
fn test_build_approval_view_property_an_unreadable_skill_hides_its_change() {
    let cases = (unreadable_texts(), proposed_lines());
    check_listings(&cases, |claimed, (unreadable, proposed)| {
        let (skill_id, _name) =
            create_asking_skill(claimed, FIRST_INSTRUCTIONS).map_err(fail)?;
        propose_readably(claimed, &skill_id, SUMMARY, &proposed)
            .map_err(fail)?;
        let readable = list_approvals(claimed).map_err(fail)?;
        let sealed = seal_unreadably(&unreadable).map_err(fail)?;
        replace_stored_instructions(claimed, &skill_id, &sealed)
            .map_err(fail)?;

        let listing = list_approvals(claimed).map_err(fail)?;

        prop_assert_eq!(find_views_of_skill(&readable, &skill_id).len(), 1);
        prop_assert!(find_views_of_skill(&listing, &skill_id).is_empty());
        Ok(())
    });
}

#[test]
fn test_build_approvals_view_property_readable_approvals_stay_listed() {
    check_mixed_proposals(|mixed| {
        let shown = find_views_of_skill(&mixed.listing, &mixed.shown_id);
        prop_assert_eq!(shown.len(), 1);
        prop_assert!(
            find_views_of_skill(&mixed.listing, &mixed.hidden_id).is_empty()
        );
        let waiting_count = mixed.listing["waiting_count"].as_u64();
        let counted = u64::try_from(count_waiting_views(&mixed.listing)).ok();
        prop_assert_eq!(waiting_count, counted);
        Ok(())
    });
}

#[test]
fn test_build_approvals_view_property_the_listing_repeats_unchanged() {
    check_listings(&unreadable_texts(), |claimed, unreadable| {
        propose_unreadably(claimed, &unreadable).map_err(fail)?;

        let first = list_approvals(claimed).map_err(fail)?;
        let second = list_approvals(claimed).map_err(fail)?;

        prop_assert_eq!(first, second);
        Ok(())
    });
}

#[test]
fn test_build_approval_view_property_opens_a_readable_proposal() {
    check_mixed_proposals(|mixed| {
        let shown = find_views_of_skill(&mixed.listing, &mixed.shown_id);
        let action = &shown[0]["approval"]["action"];
        prop_assert_eq!(
            &action["proposed_instructions"],
            &json!(mixed.proposed)
        );
        prop_assert_eq!(&action["summary"], &json!(SUMMARY));
        prop_assert_eq!(&shown[0]["is_waiting"], &json!(true));
        Ok(())
    });
}

#[test]
fn test_build_approval_view_property_describes_the_skill_change() {
    check_mixed_proposals(|mixed| {
        let shown = find_views_of_skill(&mixed.listing, &mixed.shown_id);
        let skill_change = &shown[0]["skill_change"];
        prop_assert_eq!(&skill_change["skill_name"], &json!(mixed.shown_name));
        let changes = &skill_change["changes"];
        prop_assert_eq!(
            collect_side(changes, "removed"),
            split_lines(FIRST_INSTRUCTIONS)
        );
        prop_assert_eq!(
            collect_side(changes, "added"),
            split_lines(&mixed.proposed)
        );
        Ok(())
    });
}

#[test]
fn test_build_approval_view_property_keeps_approvals_without_sealed_text() {
    let cases = (unreadable_texts(), DEPLOY_TARGET_PATTERN);
    check_listings(&cases, |claimed, (unreadable, target)| {
        propose_unreadably(claimed, &unreadable).map_err(fail)?;
        let created = claimed
            .prepared
            .device
            .run(&json!({
                "command": "create_approval",
                "run_id": null,
                "action": { "kind": "deploy", "target": target },
            }))
            .map_err(fail)?;

        let listing = list_approvals(claimed).map_err(fail)?;

        let views =
            listing["approvals"].as_array().cloned().unwrap_or_default();
        let deploy_view = views
            .iter()
            .find(|view| view["approval"]["id"] == created["id"]);
        let Some(deploy_view) = deploy_view else {
            return Err(TestCaseError::fail("the deploy approval is listed"));
        };
        let description = format!("Deploy to {target}");
        prop_assert_eq!(&deploy_view["description"], &json!(description));
        prop_assert_eq!(&deploy_view["skill_change"], &Value::Null);
        Ok(())
    });
}
