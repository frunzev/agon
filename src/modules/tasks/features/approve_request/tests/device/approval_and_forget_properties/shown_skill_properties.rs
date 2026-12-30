use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};

use crate::support::approval_and_forget_properties::unreadable_approval_desk::{
    SUMMARY, check_listings, create_asking_skill, find_views_of_skill,
    list_approvals, propose_readably,
};
use crate::support::command_builders::create_skill_command;
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::runner_access::ClaimedRun;
use crate::support::shown_approvals::describe_shown_decision;

const CHANGED_REQUEST: &str = "this request changed after it was shown, so \
     look at it again before you decide";
const DECISION_NAMES: [&str; 2] = ["approved", "denied"];
const TEXT_PATTERN: &str = "[a-z][a-z ]{0,12}";
const NAME_PATTERN: &str = "[a-z]{3,10}";

#[derive(Debug)]
struct ShownImprovement {
    skill_id: String,
    skill_name: String,
    approval_ids: Vec<String>,
    listed: Value,
}

fn show_improvements(
    claimed: &ClaimedRun,
    instructions: &str,
    proposals: &[String],
) -> Result<ShownImprovement, String> {
    let (skill_id, skill_name) = create_asking_skill(claimed, instructions)?;
    let mut approval_ids = Vec::new();
    for proposal in proposals {
        propose_readably(claimed, &skill_id, SUMMARY, proposal)?;
        let listed = list_approvals(claimed)?;
        for view in find_views_of_skill(&listed, &skill_id) {
            let approval_id = read_text(&view, "/approval/id")?;
            if !approval_ids.contains(&approval_id) {
                approval_ids.push(approval_id);
            }
        }
    }
    Ok(ShownImprovement {
        listed: list_approvals(claimed)?,
        skill_id,
        skill_name,
        approval_ids,
    })
}

fn decide(
    claimed: &ClaimedRun,
    listed: &Value,
    approval_id: &str,
    decision: &str,
) -> Result<Value, String> {
    let command = describe_shown_decision(listed, approval_id, decision);
    claimed.prepared.device.run(&command)
}

fn save_skill(
    claimed: &ClaimedRun,
    shown: &ShownImprovement,
    name: &str,
    instructions: &str,
) -> Result<Value, String> {
    let prepared = &claimed.prepared;
    let mut command =
        create_skill_command(&prepared.workspace_id, instructions);
    command["command"] = json!("update_skill");
    command["skill_id"] = json!(shown.skill_id);
    command["name"] = json!(name);
    command["improvement"] = json!("ask_me");
    prepared.device.run(&command)
}

fn read_instructions(
    claimed: &ClaimedRun,
    skill_id: &str,
) -> Result<Value, String> {
    let prepared = &claimed.prepared;
    let skills = prepared.device.run(&json!({
        "command": "list_skills",
        "workspace_id": prepared.workspace_id,
    }))?;
    let listed = skills.as_array().into_iter().flatten();
    let mut found = listed.filter(|skill| skill["id"] == skill_id);
    let skill = found.next().ok_or("the skill is listed")?;
    Ok(skill["instructions"].clone())
}

#[test]
fn test_decide_approval_property_a_skill_edited_since_is_not_improved() {
    let cases = (
        [TEXT_PATTERN, TEXT_PATTERN, TEXT_PATTERN],
        NAME_PATTERN,
        any::<bool>(),
        select(DECISION_NAMES.to_vec()),
    );
    check_listings(
        &cases,
        |claimed, (texts, new_name, is_rename, decision)| {
            let [current, proposed, edited] = texts;
            prop_assume!(current != edited);
            let shown = show_improvements(claimed, &current, &[proposed])
                .map_err(fail)?;
            let approval_id = &shown.approval_ids[0];
            let (name, instructions) = if is_rename {
                (&new_name, &current)
            } else {
                (&shown.skill_name, &edited)
            };
            save_skill(claimed, &shown, name, instructions).map_err(fail)?;

            let refused =
                decide(claimed, &shown.listed, approval_id, decision);

            prop_assert_eq!(refused, Err(CHANGED_REQUEST.to_owned()));
            let kept =
                read_instructions(claimed, &shown.skill_id).map_err(fail)?;
            prop_assert_eq!(&kept, &json!(instructions));
            let shown_again = list_approvals(claimed).map_err(fail)?;
            let decided = decide(claimed, &shown_again, approval_id, decision);
            prop_assert_eq!(decided, Ok(Value::Null));
            Ok(())
        },
    );
}

#[test]
fn test_decide_approval_property_a_second_improvement_is_looked_at_again() {
    let texts = [TEXT_PATTERN, TEXT_PATTERN, TEXT_PATTERN];
    check_listings(&texts, |claimed, [current, first, second]| {
        prop_assume!(current != first);
        let proposals = [first.clone(), second.clone()];
        let shown =
            show_improvements(claimed, &current, &proposals).map_err(fail)?;
        let [first_id, second_id] = &shown.approval_ids[..] else {
            return Err(fail("two improvements wait"));
        };
        decide(claimed, &shown.listed, first_id, "approved").map_err(fail)?;

        let refused = decide(claimed, &shown.listed, second_id, "approved");

        prop_assert_eq!(refused, Err(CHANGED_REQUEST.to_owned()));
        let kept =
            read_instructions(claimed, &shown.skill_id).map_err(fail)?;
        prop_assert_eq!(&kept, &json!(first));
        let shown_again = list_approvals(claimed).map_err(fail)?;
        decide(claimed, &shown_again, second_id, "approved").map_err(fail)?;
        let improved =
            read_instructions(claimed, &shown.skill_id).map_err(fail)?;
        prop_assert_eq!(&improved, &json!(second));
        Ok(())
    });
}
