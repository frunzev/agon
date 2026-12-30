use agon_shared::ids::DeviceId;
use agon_shared::refusals::InputProblem;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const MAXIMUM_REQUIREMENT_NAME_LENGTH: usize = 500;
pub const FEATURE_FILE_SUFFIX: &str = ".feature";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RequirementImportance {
    High,
    Medium,
    Low,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementApproval {
    pub approved_by: DeviceId,
    pub approved_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequirementReview {
    pub repository_address: String,
    pub feature: String,
    pub scenario: String,
    #[serde(default)]
    pub importance: Option<RequirementImportance>,
    #[serde(default)]
    pub approval: Option<RequirementApproval>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequirementReviewChoice {
    pub repository_address: String,
    pub feature: String,
    pub scenario: String,
    pub importance: Option<RequirementImportance>,
    pub approved: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RequirementReviewProblem {
    #[error("the {part} of a requirement cannot be empty")]
    EmptyName { part: &'static str },
    #[error(
        "the {part} of a requirement can have at most {} characters, \
         this one has {length}",
        MAXIMUM_REQUIREMENT_NAME_LENGTH
    )]
    NameTooLong { part: &'static str, length: usize },
    #[error("the {part} of a requirement cannot contain control characters")]
    ControlCharacter { part: &'static str },
    #[error("the feature {feature:?} is not a .feature file")]
    NotFeatureFile { feature: String },
}

impl InputProblem for RequirementReviewProblem {}

pub fn validate_requirement_review_choice(
    choice: &RequirementReviewChoice,
) -> Result<(), RequirementReviewProblem> {
    validate_requirement_name("repository", &choice.repository_address)?;
    validate_requirement_name("feature", &choice.feature)?;
    validate_requirement_name("scenario", &choice.scenario)?;
    if !choice.feature.ends_with(FEATURE_FILE_SUFFIX) {
        return Err(RequirementReviewProblem::NotFeatureFile {
            feature: choice.feature.clone(),
        });
    }
    Ok(())
}

fn validate_requirement_name(
    part: &'static str,
    name: &str,
) -> Result<(), RequirementReviewProblem> {
    if name.trim().is_empty() {
        return Err(RequirementReviewProblem::EmptyName { part });
    }
    let length = name.chars().count();
    if length > MAXIMUM_REQUIREMENT_NAME_LENGTH {
        return Err(RequirementReviewProblem::NameTooLong { part, length });
    }
    if name.chars().any(char::is_control) {
        return Err(RequirementReviewProblem::ControlCharacter { part });
    }
    Ok(())
}

pub fn apply_requirement_review_choice(
    reviews: &mut Vec<RequirementReview>,
    choice: &RequirementReviewChoice,
    approver: &DeviceId,
    now: DateTime<Utc>,
) {
    let position = reviews.iter().position(|review| {
        review.repository_address == choice.repository_address
            && review.feature == choice.feature
            && review.scenario == choice.scenario
    });
    let earlier_approval =
        position.and_then(|index| reviews[index].approval.clone());
    let approval = if choice.approved {
        let fresh_approval = RequirementApproval {
            approved_by: approver.clone(),
            approved_at: now,
        };
        Some(earlier_approval.unwrap_or(fresh_approval))
    } else {
        None
    };
    let review = RequirementReview {
        repository_address: choice.repository_address.clone(),
        feature: choice.feature.clone(),
        scenario: choice.scenario.clone(),
        importance: choice.importance,
        approval,
    };
    let is_empty = review.importance.is_none() && review.approval.is_none();

    match (position, is_empty) {
        (Some(index), true) => {
            reviews.remove(index);
        }
        (Some(index), false) => reviews[index] = review,
        (None, false) => reviews.push(review),
        (None, true) => {}
    }
}
