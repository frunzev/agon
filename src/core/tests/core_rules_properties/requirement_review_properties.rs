use chrono::{DateTime, Duration, Utc};
use orchestration_core::identifiers::DeviceId;
use orchestration_core::requirement_reviews::{
    MAXIMUM_REQUIREMENT_NAME_LENGTH, RequirementImportance, RequirementReview,
    RequirementReviewChoice, RequirementReviewProblem,
    apply_requirement_review_choice, validate_requirement_review_choice,
};
use proptest::prelude::*;

const FIRST_APPROVER: &str = "first-device";
const SECOND_APPROVER: &str = "second-device";
const NAME_PARTS: [&str; 3] = ["repository", "feature", "scenario"];

fn importance() -> impl Strategy<Value = Option<RequirementImportance>> {
    prop_oneof![
        Just(None),
        Just(Some(RequirementImportance::High)),
        Just(Some(RequirementImportance::Medium)),
        Just(Some(RequirementImportance::Low)),
    ]
}

fn choice() -> impl Strategy<Value = RequirementReviewChoice> {
    (0..3_usize, 0..3_usize, importance(), any::<bool>()).prop_map(
        |(feature, scenario, importance, approved)| RequirementReviewChoice {
            repository_address: "local:/work/shop".to_owned(),
            feature: format!("feature{feature}.feature"),
            scenario: format!("Scenario: case {scenario}"),
            importance,
            approved,
        },
    )
}

fn with_name(
    choice: &RequirementReviewChoice,
    part: &str,
    name: &str,
) -> RequirementReviewChoice {
    let mut renamed = choice.clone();
    match part {
        "repository" => name.clone_into(&mut renamed.repository_address),
        "feature" => name.clone_into(&mut renamed.feature),
        _ => name.clone_into(&mut renamed.scenario),
    }
    renamed
}

fn moment(seconds: i64) -> DateTime<Utc> {
    DateTime::UNIX_EPOCH + Duration::seconds(seconds)
}

fn find<'a>(
    reviews: &'a [RequirementReview],
    choice: &RequirementReviewChoice,
) -> Vec<&'a RequirementReview> {
    reviews
        .iter()
        .filter(|review| {
            review.feature == choice.feature
                && review.scenario == choice.scenario
        })
        .collect()
}

proptest! {
    #[test]
    fn test_apply_requirement_review_choice_property_last_choice_wins(
        choices in prop::collection::vec(choice(), 1..12),
    ) {
        let mut reviews = Vec::new();
        for (step, choice) in choices.iter().enumerate() {
            let seconds = i64::try_from(step).unwrap_or(i64::MAX);
            let approver = DeviceId(FIRST_APPROVER.to_owned());
            apply_requirement_review_choice(
                &mut reviews,
                choice,
                &approver,
                moment(seconds),
            );
        }

        for choice in &choices {
            let last_choice = choices
                .iter()
                .rev()
                .find(|later| {
                    later.feature == choice.feature
                        && later.scenario == choice.scenario
                })
                .unwrap_or(choice);
            let found = find(&reviews, last_choice);
            let is_empty = last_choice.importance.is_none()
                && !last_choice.approved;
            if is_empty {
                prop_assert!(found.is_empty());
                continue;
            }
            prop_assert_eq!(found.len(), 1);
            prop_assert_eq!(found[0].importance, last_choice.importance);
            prop_assert_eq!(found[0].approval.is_some(), last_choice.approved);
        }
    }

    #[test]
    fn test_apply_requirement_review_choice_property_approval_is_kept(
        choice in choice(),
        later_importance in importance(),
    ) {
        let approved = RequirementReviewChoice {
            approved: true,
            ..choice
        };
        let mut reviews = Vec::new();
        let first = DeviceId(FIRST_APPROVER.to_owned());
        let second = DeviceId(SECOND_APPROVER.to_owned());
        apply_requirement_review_choice(&mut reviews, &approved, &first, moment(1));
        let changed = RequirementReviewChoice {
            importance: later_importance,
            ..approved
        };
        apply_requirement_review_choice(&mut reviews, &changed, &second, moment(2));

        let approval = reviews[0].approval.clone();
        prop_assert_eq!(
            approval.map(|kept| (kept.approved_by, kept.approved_at)),
            Some((first, moment(1)))
        );
    }

    #[test]
    fn test_validate_requirement_review_choice_property_needs_a_feature_file(
        choice in choice(),
        extension in "[a-z]{1,6}",
    ) {
        prop_assume!(extension != "feature");
        let other_file = RequirementReviewChoice {
            feature: format!("shop.{extension}"),
            ..choice.clone()
        };

        prop_assert!(validate_requirement_review_choice(&choice).is_ok());
        let is_refused = matches!(
            validate_requirement_review_choice(&other_file),
            Err(RequirementReviewProblem::NotFeatureFile { .. })
        );
        prop_assert!(is_refused);
    }

    #[test]
    fn test_validate_requirement_review_choice_property_refuses_control_text(
        choice in choice(),
        control in prop::char::range('\u{0}', '\u{1f}'),
    ) {
        let broken = RequirementReviewChoice {
            scenario: format!("Scenario: a{control}b"),
            ..choice
        };

        let is_refused = matches!(
            validate_requirement_review_choice(&broken),
            Err(RequirementReviewProblem::ControlCharacter { .. })
        );
        prop_assert!(is_refused);
    }

    #[test]
    fn test_validate_requirement_review_choice_property_refuses_blank_names(
        choice in choice(),
        blank_name in "[ \t]{0,6}",
        part_index in 0..NAME_PARTS.len(),
    ) {
        let part = NAME_PARTS[part_index];
        let unnamed = with_name(&choice, part, &blank_name);

        prop_assert_eq!(
            validate_requirement_review_choice(&unnamed),
            Err(RequirementReviewProblem::EmptyName { part })
        );
    }

    #[test]
    fn test_validate_requirement_review_choice_property_limits_name_length(
        choice in choice(),
        length in MAXIMUM_REQUIREMENT_NAME_LENGTH - 20
            ..MAXIMUM_REQUIREMENT_NAME_LENGTH + 20,
        letter in prop_oneof![Just("a"), Just("é"), Just("中")],
    ) {
        let part = "scenario";
        let named = with_name(&choice, part, &letter.repeat(length));

        let expected = if length > MAXIMUM_REQUIREMENT_NAME_LENGTH {
            Err(RequirementReviewProblem::NameTooLong { part, length })
        } else {
            Ok(())
        };
        prop_assert_eq!(validate_requirement_review_choice(&named), expected);
    }
}
