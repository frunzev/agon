use agon_modules::agents::{
    Skill, SkillImprovement, SkillImprovementProposal,
    describe_instruction_change, parse_skill_improvements,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::edit_skills::business_rules::numbered_skills::number_skills;
use crate::edit_skills::business_rules::skill_samples::{
    improvement, instruction_text, skill_named,
};

fn block(skill_name: &str, instructions: &str) -> String {
    format!(
        "SKILL IMPROVEMENT: {skill_name}\n{instructions}\n\
         END SKILL IMPROVEMENT"
    )
}

fn proposal<'skill>(
    skill: &'skill Skill,
    instructions: &str,
) -> SkillImprovementProposal<'skill> {
    SkillImprovementProposal {
        skill,
        instructions: instructions.to_owned(),
    }
}

proptest! {
    #[test]
    fn test_parse_skill_improvements_property_proposes_only_improvable_skills(
        settings in vec(improvement(), 1..5),
        new_texts in vec(instruction_text(), 5),
        filler in "[A-Za-z ,.]{0,40}",
    ) {
        let skills = number_skills(&settings);
        let mut message = filler.clone();
        for (skill, new_text) in skills.iter().zip(&new_texts) {
            message.push('\n');
            message.push_str(&block(&skill.name, new_text));
        }
        let skill_references: Vec<&Skill> = skills.iter().collect();

        let proposals = parse_skill_improvements(&message, &skill_references);

        let mut expected = Vec::new();
        for (skill, new_text) in skills.iter().zip(&new_texts) {
            let is_improvable = skill.improvement != SkillImprovement::Never;
            let is_changed = new_text.trim() != skill.instructions;
            if is_improvable && is_changed {
                expected.push(proposal(skill, new_text.trim()));
            }
        }
        prop_assert_eq!(proposals, expected);
    }

    #[test]
    fn test_parse_skill_improvements_property_ignores_messages_without_blocks(
        message in "[A-Za-z0-9 ,.:\n]{0,200}",
        setting in improvement(),
    ) {
        let skill = skill_named(1, "release", setting);
        prop_assume!(!message.contains("SKILL IMPROVEMENT"));

        let proposals = parse_skill_improvements(&message, &[&skill]);

        prop_assert_eq!(proposals, Vec::new());
    }

    #[test]
    fn test_describe_instruction_change_property_counts_appended_lines(
        previous in instruction_text(),
        appended_count in 1_usize..6,
    ) {
        let mut proposed_lines = vec![previous.clone()];
        for index in 0..appended_count {
            proposed_lines.push(format!("New step {index}."));
        }
        let proposed = proposed_lines.join("\n");

        let summary = describe_instruction_change(&previous, &proposed);

        let noun = if appended_count == 1 { "line" } else { "lines" };
        let expected =
            format!("{appended_count} {noun} added, 0 lines removed");
        prop_assert_eq!(summary, expected);
    }
}
