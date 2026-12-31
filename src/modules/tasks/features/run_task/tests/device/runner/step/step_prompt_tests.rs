use agon_modules::agents::{Skill, SkillImprovement, SkillSource, SkillUsage};
use agon_modules::tasks::{UpstreamResult, compose_step_prompt};
use agon_shared::ids::SkillId;
use agon_shared::scope::Scope;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

fn skill_with(name: &str, instructions: &str) -> Skill {
    Skill {
        id: SkillId(Uuid::from_u128(1)),
        name: name.to_string(),
        summary: String::new(),
        instructions: instructions.to_string(),
        scope: Scope::everywhere(),
        usage: SkillUsage::WhenChosen,
        source: SkillSource::BuiltIn,
        improvement: SkillImprovement::Never,
        history: Vec::new(),
        instructions_proof: None,
        proof: None,
    }
}

fn any_part() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9][a-zA-Z0-9 .,]{0,30}"
}

proptest! {
    #[test]
    fn test_compose_step_prompt_property_keeps_every_part_in_order(
        instruction in any_part(),
        details in any_part(),
        skill_parts in vec((any_part(), any_part()), 0..3),
        upstream_parts in vec((any_part(), any_part()), 0..3),
    ) {
        let skills: Vec<Skill> = skill_parts
            .iter()
            .map(|(name, instructions)| skill_with(name, instructions))
            .collect();
        let skill_references: Vec<&Skill> = skills.iter().collect();
        let upstream_results: Vec<UpstreamResult> = upstream_parts
            .iter()
            .map(|(step_name, final_message)| UpstreamResult {
                step_name: step_name.clone(),
                final_message: final_message.clone(),
            })
            .collect();

        let prompt = compose_step_prompt(
            &instruction,
            &details,
            &[],
            &skill_references,
            &upstream_results,
        );

        prop_assert!(prompt.starts_with(&instruction));
        let mut searched_from = instruction.len();
        let mut expected_parts = vec![details.clone()];
        for skill in &skills {
            expected_parts.push(skill.instructions.clone());
        }
        for upstream in &upstream_results {
            expected_parts.push(upstream.final_message.clone());
        }
        for part in expected_parts {
            let rest = &prompt[searched_from..];
            let found = rest.find(&part);
            prop_assert!(found.is_some());
            searched_from += found.unwrap_or_default() + part.len();
        }
    }

    #[test]
    fn test_compose_step_prompt_property_never_panics_on_any_text(
        instruction in any::<String>(),
        details in any::<String>(),
        final_message in any::<String>(),
    ) {
        let upstream = UpstreamResult {
            step_name: "plan".to_string(),
            final_message: final_message.clone(),
        };

        let prompt = compose_step_prompt(
            &instruction,
            &details,
            &[],
            &[],
            &[upstream],
        );

        prop_assert!(prompt.ends_with(&final_message));
        if !instruction.trim().is_empty() {
            prop_assert!(prompt.starts_with(&instruction));
        }
    }

    #[test]
    fn test_compose_step_prompt_property_names_every_repository_folder(
        details in any_part(),
        folders in vec("[a-z][a-z0-9-]{0,20}", 0..4),
    ) {
        let prompt = compose_step_prompt("", &details, &folders, &[], &[]);

        let has_section = prompt.contains("## Where the code is");
        prop_assert_eq!(has_section, !folders.is_empty());
        for folder in &folders {
            let listed_folder = format!("\n- {folder}/");
            prop_assert!(prompt.contains(&listed_folder));
        }
    }
}

fn skill_improved_by(name: &str, improvement: SkillImprovement) -> Skill {
    Skill {
        improvement,
        ..skill_with(name, "Use fastlane.")
    }
}

fn improvement() -> impl Strategy<Value = SkillImprovement> {
    prop_oneof![
        Just(SkillImprovement::Never),
        Just(SkillImprovement::AskMe),
        Just(SkillImprovement::Auto),
    ]
}

proptest! {
    #[test]
    fn test_compose_step_prompt_property_invites_only_improvable_skills(
        settings in vec(improvement(), 0..4),
    ) {
        let mut skills = Vec::new();
        for (index, setting) in settings.iter().enumerate() {
            skills.push(skill_improved_by(&format!("skill-{index}"), *setting));
        }
        let skill_references: Vec<&Skill> = skills.iter().collect();

        let prompt =
            compose_step_prompt("Build", "", &[], &skill_references, &[]);

        let has_invitation = prompt.contains("## Improving skills");
        let is_any_improvable = settings
            .iter()
            .any(|setting| *setting != SkillImprovement::Never);
        prop_assert_eq!(has_invitation, is_any_improvable);
        for skill in &skills {
            let invitation_end = prompt.rfind("change.").unwrap_or_default();
            let named = prompt
                .find("## Improving skills")
                .is_some_and(|start| {
                    prompt[start..invitation_end].contains(&skill.name)
                });
            let is_improvable = skill.improvement != SkillImprovement::Never;
            prop_assert_eq!(named, is_improvable);
        }
    }
}
