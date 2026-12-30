use agon_modules::projects::{
    RequirementImportance, RequirementReview, RequirementReviewChoice,
    SetRequirementReviewRequest,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::ProjectId;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::deletion_fixtures::project_path;
use crate::support::server_properties::fixtures::{
    Account, create_account, create_project, identity_from_seed,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const REVIEW_CASES: u32 = 6;
const STRANGER_SEED: u8 = 94;

fn importance() -> impl Strategy<Value = Option<RequirementImportance>> {
    prop_oneof![
        Just(None),
        Just(Some(RequirementImportance::High)),
        Just(Some(RequirementImportance::Medium)),
        Just(Some(RequirementImportance::Low)),
    ]
}

fn review_choice() -> impl Strategy<Value = RequirementReviewChoice> {
    (
        "[a-z]{1,10}",
        "Scenario: [a-z ]{1,20}[a-z]",
        importance(),
        any::<bool>(),
    )
        .prop_map(|(feature, scenario, importance, approved)| {
            RequirementReviewChoice {
                repository_address: "local:/work/shop".to_owned(),
                feature: format!("{feature}.feature"),
                scenario,
                importance,
                approved,
            }
        })
}

fn approved_choice() -> RequirementReviewChoice {
    RequirementReviewChoice {
        repository_address: "local:/work/shop".to_owned(),
        feature: "shop.feature".to_owned(),
        scenario: "Scenario: pay".to_owned(),
        importance: None,
        approved: true,
    }
}

fn reviews_path(project_id: ProjectId) -> String {
    format!("/projects/{}/requirement-reviews", project_id.0)
}

async fn put_review(
    test: &TestServer,
    identity: &DeviceIdentity,
    project_id: ProjectId,
    choice: RequirementReviewChoice,
) -> (StatusCode, Option<Vec<RequirementReview>>) {
    let request = SetRequirementReviewRequest { choice };
    let response = test
        .put(identity, &reviews_path(project_id), &request)
        .await;
    let reviews = (response.status == StatusCode::OK).then(|| response.json());
    (response.status, reviews)
}

async fn list_reviews(
    test: &TestServer,
    account: &Account,
    project_id: ProjectId,
) -> Vec<RequirementReview> {
    let response = test.get(&account.owner, &reviews_path(project_id)).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

fn is_empty_choice(choice: &RequirementReviewChoice) -> bool {
    choice.importance.is_none() && !choice.approved
}

#[test]
fn test_set_requirement_review_refuses_outsiders() {
    let test = TestServer::start();
    let stranger = identity_from_seed(STRANGER_SEED);

    let (status, listed) = block_on(async {
        let account = create_account(&test).await;
        let project = create_project(&test, &account).await;
        let choice = approved_choice();
        let (status, _) =
            put_review(&test, &stranger, project.id, choice).await;
        (status, list_reviews(&test, &account, project.id).await)
    });

    assert!(status.is_client_error(), "{status}");
    assert_eq!(listed, Vec::new());
}

#[test]
fn test_set_requirement_review_refuses_a_file_that_is_not_a_feature() {
    let test = TestServer::start();

    let status = block_on(async {
        let account = create_account(&test).await;
        let project = create_project(&test, &account).await;
        let choice = RequirementReviewChoice {
            feature: "shop.txt".to_owned(),
            importance: Some(RequirementImportance::High),
            approved: false,
            ..approved_choice()
        };
        put_review(&test, &account.owner, project.id, choice)
            .await
            .0
    });

    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[test]
fn test_delete_project_removes_its_requirement_reviews() {
    let test = TestServer::start();

    let state = block_on(async {
        let account = create_account(&test).await;
        let project = create_project(&test, &account).await;
        let choice = RequirementReviewChoice {
            importance: Some(RequirementImportance::Low),
            ..approved_choice()
        };
        put_review(&test, &account.owner, project.id, choice).await;
        let response =
            test.delete(&account.owner, &project_path(project.id)).await;
        assert!(response.status.is_success(), "{response:?}");
        test.server.snapshot_state().expect("the state is readable")
    });

    assert!(state.requirement_reviews.is_empty());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REVIEW_CASES))]

    #[test]
    fn test_set_requirement_review_property_the_choice_is_kept(
        choice in review_choice(),
    ) {
        let test = TestServer::start();

        let (owner_id, answered, listed) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let (_, answered) =
                put_review(&test, &account.owner, project.id, choice.clone())
                    .await;
            let listed = list_reviews(&test, &account, project.id).await;
            (account.owner.device_id(), answered, listed)
        });

        prop_assert_eq!(answered.as_ref(), Some(&listed));
        if is_empty_choice(&choice) {
            prop_assert!(listed.is_empty());
            return Ok(());
        }
        prop_assert_eq!(listed.len(), 1);
        let review = &listed[0];
        prop_assert_eq!(&review.scenario, &choice.scenario);
        prop_assert_eq!(review.importance, choice.importance);
        prop_assert_eq!(review.approval.is_some(), choice.approved);
        if let Some(approval) = &review.approval {
            prop_assert_eq!(&approval.approved_by, &owner_id);
        }
    }

    #[test]
    fn test_set_requirement_review_property_an_empty_choice_clears_it(
        choice in review_choice(),
    ) {
        let test = TestServer::start();
        let empty_choice = RequirementReviewChoice {
            importance: None,
            approved: false,
            ..choice.clone()
        };

        let cleared = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let owner = &account.owner;
            put_review(&test, owner, project.id, choice).await;
            put_review(&test, owner, project.id, empty_choice).await.1
        });

        prop_assert_eq!(cleared, Some(Vec::new()));
        let state = test.server.snapshot_state()?;
        prop_assert!(state.requirement_reviews.is_empty());
    }

    #[test]
    fn test_set_requirement_review_property_approval_keeps_its_first_moment(
        choice in review_choice(),
    ) {
        let test = TestServer::start();
        let approved_choice = RequirementReviewChoice {
            approved: true,
            ..choice
        };

        let (first, second) = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let owner = &account.owner;
            let (_, first) =
                put_review(&test, owner, project.id, approved_choice.clone())
                    .await;
            let (_, second) =
                put_review(&test, owner, project.id, approved_choice).await;
            (first, second)
        });

        let first_approval = first.and_then(|reviews| reviews[0].approval.clone());
        let second_approval =
            second.and_then(|reviews| reviews[0].approval.clone());
        prop_assert!(first_approval.is_some());
        prop_assert_eq!(first_approval, second_approval);
    }
}
