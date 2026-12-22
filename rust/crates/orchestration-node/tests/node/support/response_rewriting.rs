use axum::body::{Body, to_bytes};
use axum::http::StatusCode;
use axum::http::header::CONTENT_LENGTH;
use axum::response::{IntoResponse, Response};
use serde_json::{Value, json};

const BODY_LIMIT: usize = 16 * 1024 * 1024;
const BYTE_VALUES: u64 = 256;

pub async fn rewrite_json_response(
    response: Response,
    rewrite: impl FnOnce(&mut Value),
) -> Response {
    let (mut parts, body) = response.into_parts();
    let Ok(body_bytes) = to_bytes(body, BODY_LIMIT).await else {
        return StatusCode::BAD_GATEWAY.into_response();
    };
    let Ok(mut json_body) = serde_json::from_slice::<Value>(&body_bytes)
    else {
        return Response::from_parts(parts, Body::from(body_bytes));
    };

    rewrite(&mut json_body);
    parts.headers.remove(CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(json_body.to_string()))
}

pub fn shift_first_byte(bytes: &mut Value) {
    let Some(first_byte) = bytes.get_mut(0) else {
        return;
    };
    let first_value = first_byte.as_u64().unwrap_or_default();
    *first_byte = json!((first_value + 1) % BYTE_VALUES);
}
