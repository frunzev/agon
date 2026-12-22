use orchestration_core::library::{Skill, SkillImprovement};

use crate::skill_samples::skill_named;

pub fn number_skills(settings: &[SkillImprovement]) -> Vec<Skill> {
    let mut skills = Vec::new();
    for (index, setting) in settings.iter().enumerate() {
        let number = u128::try_from(index).unwrap_or_default();
        let name = format!("skill-{index}");
        skills.push(skill_named(number, &name, *setting));
    }
    skills
}
