use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};

use crate::support::approval_and_forget_properties::unreadable_approval_desk::{
    FIRST_INSTRUCTIONS, SUMMARY, check_listings, collect_side,
    create_asking_skill, find_views_of_skill, list_approvals, propose_readably,
};
use crate::support::property_failure::fail;
use crate::support::runner_access::ClaimedRun;

const LINE_PATTERN: &str = "[a-z][a-z ]{0,12}";
const MOST_LINES: usize = 5;
const SUMMARY_PATTERN: &str = "[0-9] lines? (added|removed)";

fn lines_text() -> impl Strategy<Value = Vec<String>> {
    vec(LINE_PATTERN, 1..=MOST_LINES)
}

fn find_approval_view(
    claimed: &ClaimedRun,
    skill_id: &str,
) -> Result<Value, String> {
    let listing = list_approvals(claimed)?;
    find_views_of_skill(&listing, skill_id)
        .into_iter()
        .next()
        .ok_or_else(|| "the proposal is listed".to_owned())
}

#[test]
fn test_open_improvement_proposal_property_the_proposal_opens_to_plaintext() {
    let cases = (lines_text(), "[a-z]{18,24}");
    check_listings(&cases, |claimed, (proposed_lines, secret_word)| {
        let proposed = format!("{}\n{secret_word}", proposed_lines.join("\n"));
        let (skill_id, _) =
            create_asking_skill(claimed, FIRST_INSTRUCTIONS).map_err(fail)?;

        propose_readably(claimed, &skill_id, SUMMARY, &proposed)
            .map_err(fail)?;

        let view = find_approval_view(claimed, &skill_id).map_err(fail)?;
        let action = &view["approval"]["action"];
        prop_assert_eq!(&action["proposed_instructions"], &json!(proposed));
        let stored =
            claimed.prepared.server.read_stored_state().map_err(fail)?;
        prop_assert!(!stored.contains(&secret_word));
        Ok(())
    });
}

#[test]
fn test_open_improvement_proposal_property_keeps_every_other_field() {
    let cases = (lines_text(), SUMMARY_PATTERN);
    check_listings(&cases, |claimed, (proposed_lines, summary)| {
        let (skill_id, _) =
            create_asking_skill(claimed, FIRST_INSTRUCTIONS).map_err(fail)?;

        propose_readably(
            claimed,
            &skill_id,
            &summary,
            &proposed_lines.join("\n"),
        )
        .map_err(fail)?;

        let first = find_approval_view(claimed, &skill_id).map_err(fail)?;
        let second = find_approval_view(claimed, &skill_id).map_err(fail)?;
        let approval = &first["approval"];
        prop_assert_eq!(&approval["action"]["kind"], "improve_skill");
        prop_assert_eq!(&approval["action"]["summary"], &json!(summary));
        let run_id = claimed.assignment.run.id.0.to_string();
        prop_assert_eq!(&approval["run_id"], &json!(run_id));
        prop_assert_eq!(&approval["decision"], &Value::Null);
        prop_assert_eq!(&first["is_waiting"], true);
        prop_assert_eq!(&first, &second);
        Ok(())
    });
}

#[test]
fn test_open_improvement_proposal_property_other_approvals_pass_unchanged() {
    check_listings(&"[a-z]{3,10}", |claimed, target| {
        let action = json!({ "kind": "deploy", "target": target });
        let created = claimed
            .prepared
            .device
            .run(&json!({
                "command": "create_approval",
                "run_id": null,
                "action": action,
            }))
            .map_err(fail)?;

        let listed = list_approvals(claimed).map_err(fail)?;

        let views =
            listed["approvals"].as_array().cloned().unwrap_or_default();
        let view = views
            .iter()
            .find(|view| view["approval"]["id"] == created["id"])
            .ok_or_else(|| fail("the approval is listed"))?;
        prop_assert_eq!(&view["approval"], &created);
        prop_assert_eq!(&view["skill_change"], &Value::Null);
        Ok(())
    });
}

#[test]
fn test_describe_skill_change_property_the_diff_rebuilds_both_versions() {
    let cases = (lines_text(), lines_text());
    check_listings(&cases, |claimed, (current_lines, proposed_lines)| {
        let current = current_lines.join("\n");
        let (skill_id, name) =
            create_asking_skill(claimed, &current).map_err(fail)?;

        propose_readably(
            claimed,
            &skill_id,
            "changed",
            &proposed_lines.join("\n"),
        )
        .map_err(fail)?;

        let view = find_approval_view(claimed, &skill_id).map_err(fail)?;
        let skill_change = &view["skill_change"];
        prop_assert_eq!(&skill_change["skill_name"], &json!(name));
        let changes = &skill_change["changes"];
        prop_assert_eq!(collect_side(changes, "removed"), current_lines);
        prop_assert_eq!(collect_side(changes, "added"), proposed_lines);
        Ok(())
    });
}

#[test]
fn test_describe_skill_change_property_hidden_characters_are_written_out() {
    let hidden = select(vec!['\u{200b}', '\u{202e}', '\u{1b}', '\u{e0041}']);
    let cases = (lines_text(), hidden, LINE_PATTERN);
    check_listings(&cases, |claimed, (current_lines, hidden, line)| {
        let current = current_lines.join("\n");
        let (skill_id, _) =
            create_asking_skill(claimed, &current).map_err(fail)?;
        let proposed = format!("{line}{hidden}{line}");

        propose_readably(claimed, &skill_id, "changed", &proposed)
            .map_err(fail)?;

        let view = find_approval_view(claimed, &skill_id).map_err(fail)?;
        let shown = format!("{line}{}{line}", hidden.escape_unicode());
        let changes = &view["skill_change"]["changes"];
        let action = &view["approval"]["action"];
        prop_assert_eq!(collect_side(changes, "added"), [shown.clone()]);
        prop_assert_eq!(&action["proposed_instructions"], &json!(shown));
        Ok(())
    });
}

#[test]
fn test_describe_skill_change_property_the_same_text_changes_nothing() {
    check_listings(&lines_text(), |claimed, lines| {
        let text = lines.join("\n");
        let (skill_id, _) =
            create_asking_skill(claimed, &text).map_err(fail)?;

        propose_readably(claimed, &skill_id, "no change", &text)
            .map_err(fail)?;

        let view = find_approval_view(claimed, &skill_id).map_err(fail)?;
        let mut expected = Vec::new();
        for line in &lines {
            expected.push(json!({ "unchanged": line }));
        }
        prop_assert_eq!(&view["skill_change"]["changes"], &json!(expected));
        Ok(())
    });
}

#[test]
fn test_describe_skill_change_property_a_deleted_skill_shows_no_change() {
    check_listings(&lines_text(), |claimed, proposed_lines| {
        let (skill_id, _) =
            create_asking_skill(claimed, FIRST_INSTRUCTIONS).map_err(fail)?;
        propose_readably(
            claimed,
            &skill_id,
            "changed",
            &proposed_lines.join("\n"),
        )
        .map_err(fail)?;

        claimed
            .prepared
            .device
            .run(&json!({ "command": "delete_skill", "skill_id": skill_id }))
            .map_err(fail)?;

        let view = find_approval_view(claimed, &skill_id).map_err(fail)?;
        prop_assert_eq!(&view["skill_change"], &Value::Null);
        let proposed = &view["approval"]["action"]["proposed_instructions"];
        prop_assert_eq!(proposed, &json!(proposed_lines.join("\n")));
        Ok(())
    });
}
