use axum::body::Body;
use axum::http::{HeaderValue, Method, Request};
use orchestration_api::routes::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use orchestration_security::request_signing::RequestHeaderValues;

pub fn build_request(
    method: Method,
    path: &str,
    body: Body,
    header_values: Option<&RequestHeaderValues>,
) -> Request<Body> {
    let mut request = Request::builder()
        .method(method)
        .uri(path)
        .header("content-type", "application/json")
        .body(body)
        .expect("the test request is well formed");
    if let Some(header_values) = header_values {
        let headers = request.headers_mut();
        headers.insert(DEVICE_HEADER, header_value(&header_values.device_id));
        headers
            .insert(TIMESTAMP_HEADER, header_value(&header_values.timestamp));
        headers
            .insert(SIGNATURE_HEADER, header_value(&header_values.signature));
        headers.insert(NONCE_HEADER, header_value(&header_values.nonce));
        headers
            .insert(BODY_HASH_HEADER, header_value(&header_values.body_hash));
    }
    request
}

fn header_value(text: &str) -> HeaderValue {
    HeaderValue::from_str(text).expect("header text is visible ASCII")
}
