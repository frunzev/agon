use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::runners_steps::captured;

pub fn check_refusal_words(
    refusal: Option<&str>,
    captures: &StepCaptures,
) -> Result<(), String> {
    let expected_words = captured(captures, 0)?;
    let told_words = refusal.unwrap_or_default();
    if !told_words.contains(&expected_words) {
        return Err(format!("the refusal was {told_words:?}"));
    }
    Ok(())
}
