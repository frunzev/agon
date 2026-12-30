use std::sync::Arc;

use agon_modules::devices::build_router;
use agon_modules::projects::PROJECTS;
use agon_modules::tasks::{RUNS, TASKS};
use agon_modules::workflows::WORKFLOWS;
use agon_shared::encryption::{
    ENDPOINT_PUBLIC_KEY_LENGTH, RequestHeaderValues, RequestReceiver,
    sign_request,
};
use axum::Router;
use axum::body::Body;
use axum::http::{Method, StatusCode};
use proptest::prelude::*;
use proptest::sample::select;
use tower::ServiceExt;

use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::test_client::{TestServer, block_on};
use crate::support::server_properties::test_requests::build_request;

const RECEIVER_CASES: u32 = 24;
const READ_PATHS: [&str; 4] = [PROJECTS, TASKS, WORKFLOWS, RUNS];

fn any_receiver() -> impl Strategy<Value = RequestReceiver> {
    prop_oneof![
        Just(RequestReceiver::WebServer),
        any::<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>()
            .prop_map(RequestReceiver::PeerServer),
    ]
}

async fn ask(
    router: &Router,
    path: &str,
    headers: &RequestHeaderValues,
) -> StatusCode {
    let request =
        build_request(Method::GET, path, Body::empty(), Some(headers));
    let answer = router
        .clone()
        .oneshot(request)
        .await
        .expect("the router never fails");
    answer.status()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RECEIVER_CASES))]

    #[test]
    fn test_build_router_property_a_request_for_another_server_is_refused(
        [receiver, other_receiver] in [any_receiver(), any_receiver()],
        path in select(READ_PATHS.to_vec()),
    ) {
        prop_assume!(receiver != other_receiver);
        let test = TestServer::start();
        let router = build_router(Arc::clone(&test.server), receiver);
        let other_router =
            build_router(Arc::clone(&test.server), other_receiver);

        let statuses = block_on(async {
            let owner = create_account(&test).await.owner;
            let signature = sign_request(
                &owner,
                &receiver,
                Method::GET.as_str(),
                path,
                test.now(),
                &[],
            )?;
            let headers = signature.to_header_values();
            let passed_on = ask(&other_router, path, &headers).await;
            let direct = ask(&router, path, &headers).await;
            Ok::<_, TestCaseError>([passed_on, direct])
        })?;

        prop_assert_eq!(statuses, [StatusCode::UNAUTHORIZED, StatusCode::OK]);
    }
}
