use agon_shared::answering::ServerError;
use agon_shared::refusals::Refusal;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use proptest::prelude::*;

const REASON: &str = "\\PC{0,40}";

fn any_refusal() -> impl Strategy<Value = (Refusal, StatusCode)> {
    prop_oneof![
        Just((Refusal::NotFound("the task"), StatusCode::NOT_FOUND)),
        Just((Refusal::Forbidden("not yours"), StatusCode::FORBIDDEN)),
        REASON.prop_map(|reason| {
            (Refusal::Conflict(reason), StatusCode::CONFLICT)
        }),
        REASON.prop_map(|reason| {
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            (Refusal::Invalid(reason), status)
        }),
        Just((
            Refusal::UnreadWorkspaceKey,
            StatusCode::PRECONDITION_REQUIRED
        )),
    ]
}

proptest! {
    #[test]
    fn test_server_error_property_a_refusal_keeps_its_text_and_status(
        (refusal, status) in any_refusal(),
    ) {
        let answer = ServerError::from(refusal.clone());

        prop_assert_eq!(answer.to_string(), refusal.to_string());
        prop_assert_eq!(answer.into_response().status(), status);
    }
}
