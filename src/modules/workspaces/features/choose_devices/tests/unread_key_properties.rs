use std::sync::Arc;

use agon_modules::workspaces::refuse_unread_keys;
use agon_shared::ids::DeviceId;
use agon_shared::wire::{DEVICE_HEADER, KEY_REVISION_HEADER};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use axum::middleware::from_fn_with_state;
use axum::routing::get;
use proptest::prelude::*;
use tower::ServiceExt;

use crate::made_up_account::{
    MadeUpServer, any_people, place_people, rewrite_book,
};

const PAGE: &str = "/any-page";

fn open_page(
    server: &Arc<MadeUpServer>,
    device_id: Option<&DeviceId>,
    stated_revision: Option<&str>,
) -> StatusCode {
    let mut request = Request::builder().uri(PAGE);
    if let Some(device_id) = device_id {
        request = request.header(DEVICE_HEADER, &device_id.0);
    }
    if let Some(revision) = stated_revision {
        request = request.header(KEY_REVISION_HEADER, revision);
    }
    let request = request.body(Body::empty()).expect("it is complete");
    let guard = from_fn_with_state(
        Arc::clone(server),
        refuse_unread_keys::<MadeUpServer>,
    );
    let router: Router =
        Router::new().route(PAGE, get(async || "page")).layer(guard);
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("the test runtime starts");
    let answer = runtime.block_on(router.oneshot(request));
    answer.expect("it answers").status()
}

fn any_stated_revision() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<u8>().prop_map(|revision| revision.to_string()),
        any::<u64>().prop_map(|revision| revision.to_string()),
        "[a-z -]{0,6}",
    ]
}

proptest! {
    #[test]
    fn test_refuse_unread_keys_property_stops_only_who_has_a_new_key(
        people in any_people(),
        unread in any::<[bool; 4]>(),
    ) {
        let (mut account, identities) = place_people(&people);
        for (identity, is_unread) in identities.iter().zip(unread) {
            if is_unread {
                rewrite_book(&mut account.book, |saved| {
                    saved.unread_new_keys.insert(identity.device_id());
                });
            }
        }
        let server = MadeUpServer::with(account);

        for (identity, is_unread) in identities.iter().zip(unread) {
            let expected = if is_unread {
                StatusCode::PRECONDITION_REQUIRED
            } else {
                StatusCode::OK
            };
            let status = open_page(&server, Some(&identity.device_id()), None);
            prop_assert_eq!(status, expected);
        }
        prop_assert_eq!(open_page(&server, None, None), StatusCode::OK);
    }

    #[test]
    fn test_refuse_unread_keys_property_stops_who_states_another_revision(
        people in any_people(),
        revisions in any::<[u8; 4]>(),
        stated in any_stated_revision(),
    ) {
        let (mut account, identities) = place_people(&people);
        for (identity, revision) in identities.iter().zip(revisions) {
            rewrite_book(&mut account.book, |saved| {
                let device_id = identity.device_id();
                saved.key_revisions.insert(device_id, u64::from(revision));
            });
        }
        let server = MadeUpServer::with(account);

        for (identity, revision) in identities.iter().zip(revisions) {
            let device_id = identity.device_id();
            let current = revision.to_string();
            let status = |stated: &str| {
                open_page(&server, Some(&device_id), Some(stated))
            };
            let expected = if stated == current {
                StatusCode::OK
            } else {
                StatusCode::PRECONDITION_REQUIRED
            };
            prop_assert_eq!(status(&stated), expected);
            prop_assert_eq!(status(&current), StatusCode::OK);
        }
    }
}
