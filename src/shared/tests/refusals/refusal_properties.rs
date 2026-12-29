use agon_shared::names::validate_name;
use agon_shared::refusals::Refusal;
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_refusal_property_a_name_problem_is_invalid_and_keeps_its_text(
        name in "[A-Z _.]{0,60}",
    ) {
        if let Err(problem) = validate_name(&name) {
            let text = problem.to_string();
            let refusal = Refusal::from(problem);

            prop_assert_eq!(refusal.to_string(), text.as_str());
            prop_assert_eq!(refusal, Refusal::Invalid(text));
        }
    }
}
