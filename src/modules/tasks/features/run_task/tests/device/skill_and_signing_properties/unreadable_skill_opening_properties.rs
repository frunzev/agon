use proptest::prelude::*;

use crate::support::approval_and_forget_properties::unreadable_approval_desk::{
    FIRST_INSTRUCTIONS, ListingCheck, check_listings, proposed_lines,
    unreadable_texts,
};
use crate::support::property_failure::fail;
use crate::support::runner_access::ClaimedRun;
use crate::support::skill_and_signing_properties::unreadable_skill_desk::{
    UNREADABLE_PROBLEM, UnreadableSkill, check_sealed_skill_is_kept,
    check_unreadable_skills, create_unreadable_skill, find_listed_skill,
    list_skills, undo_skill_change, update_skill,
};

fn check_unreadable_edits<Check>(check: Check)
where
    Check: Fn(&ClaimedRun, &UnreadableSkill, &str) -> ListingCheck,
{
    let cases = (unreadable_texts(), proposed_lines());
    check_listings(&cases, |claimed, (unreadable, edited_lines)| {
        let broken =
            create_unreadable_skill(claimed, &unreadable).map_err(fail)?;
        check(claimed, &broken, &edited_lines)
    });
}

#[test]
fn test_open_skill_property_editing_an_unreadable_skill_fails_clearly() {
    check_unreadable_edits(|claimed, broken, edited_lines| {
        let edited = update_skill(claimed, &broken.created, edited_lines);

        prop_assert_eq!(edited, Err(UNREADABLE_PROBLEM.to_owned()));
        check_sealed_skill_is_kept(claimed, broken)?;
        Ok(())
    });
}

#[test]
fn test_open_skill_property_undoing_the_agent_change_brings_it_back() {
    check_unreadable_skills(|claimed, broken| {
        let skill = &broken.created;

        let restored = undo_skill_change(claimed, &skill.id).map_err(fail)?;

        prop_assert_eq!(&restored["instructions"], FIRST_INSTRUCTIONS);
        let listed = list_skills(claimed).map_err(fail)?;
        let listed_skill = find_listed_skill(&listed, &skill.id);
        let listed_skill = listed_skill.ok_or_else(|| fail("listed again"))?;
        prop_assert_eq!(&listed_skill["instructions"], FIRST_INSTRUCTIONS);
        Ok(())
    });
}

#[test]
fn test_open_skill_property_a_failed_edit_leaves_the_listing_alone() {
    check_unreadable_edits(|claimed, broken, edited_lines| {
        let before = list_skills(claimed).map_err(fail)?;

        let _refused = update_skill(claimed, &broken.created, edited_lines);

        let after = list_skills(claimed).map_err(fail)?;
        prop_assert_eq!(after, before);
        Ok(())
    });
}
