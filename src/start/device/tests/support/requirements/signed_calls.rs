use std::io::{Read, Write};
use std::net::TcpStream;

use agon_shared::encryption::{
    DeviceIdentity, RequestHeaderValues, RequestReceiver, sign_request,
};
use agon_shared::wire::{
    BODY_HASH_HEADER, DEVICE_HEADER, NONCE_HEADER, SIGNATURE_HEADER,
    TIMESTAMP_HEADER,
};
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::support::error_description::describe;

pub const TASK_LIST_PATH: &str = "/tasks";
pub const NEXT_RUN_PATH: &str = "/runners/claim";
pub const READING_METHOD: &str = "GET";
pub const CLAIMING_METHOD: &str = "POST";
pub const CHANGING_METHOD: &str = "PUT";
const ADDRESS_SCHEME: &str = "http://";
const ANSWER_SEPARATOR: &str = "\r\n\r\n";
const SUCCESS_STATUSES: std::ops::Range<u16> = 200..300;

#[derive(Clone, Debug)]
pub struct SignedCall {
    pub method: &'static str,
    pub path: String,
    pub body: String,
    pub headers: RequestHeaderValues,
}

#[derive(Clone, Debug)]
pub struct CallAnswer {
    pub status: u16,
    pub message: String,
}

impl CallAnswer {
    pub fn is_refused(&self) -> bool {
        !SUCCESS_STATUSES.contains(&self.status)
    }
}

pub fn sign_call(
    identity: &DeviceIdentity,
    method: &'static str,
    path: &str,
    signed_at: DateTime<Utc>,
) -> Result<SignedCall, String> {
    sign_call_with_body(identity, method, path, String::new(), signed_at)
}

pub fn sign_call_with_body(
    identity: &DeviceIdentity,
    method: &'static str,
    path: &str,
    body: String,
    signed_at: DateTime<Utc>,
) -> Result<SignedCall, String> {
    let signature = sign_request(
        identity,
        &RequestReceiver::WebServer,
        method,
        path,
        signed_at,
        body.as_bytes(),
    )
    .map_err(describe)?;
    Ok(SignedCall {
        method,
        path: path.to_owned(),
        body,
        headers: signature.to_header_values(),
    })
}

fn render_request(host: &str, call: &SignedCall) -> String {
    let headers = &call.headers;
    format!(
        "{} {} HTTP/1.1\r\nhost: {host}\r\n{DEVICE_HEADER}: {}\r\n\
         {TIMESTAMP_HEADER}: {}\r\n{NONCE_HEADER}: {}\r\n\
         {BODY_HASH_HEADER}: {}\r\n{SIGNATURE_HEADER}: {}\r\n\
         content-length: {}\r\nconnection: close\r\n\r\n{}",
        call.method,
        call.path,
        headers.device_id,
        headers.timestamp,
        headers.nonce,
        headers.body_hash,
        headers.signature,
        call.body.len(),
        call.body,
    )
}

fn read_answer(answer_text: &str) -> Result<CallAnswer, String> {
    let status_text = answer_text
        .split_whitespace()
        .nth(1)
        .ok_or("the server answered no status")?;
    let status = status_text.parse().map_err(describe)?;
    let body_text = answer_text
        .split_once(ANSWER_SEPARATOR)
        .map(|(_head, body)| body)
        .unwrap_or_default();
    let body: Value = serde_json::from_str(body_text).unwrap_or_default();
    let message = body["message"].as_str().unwrap_or_default().to_owned();
    Ok(CallAnswer { status, message })
}

pub fn send_call(
    server_address: &str,
    call: &SignedCall,
) -> Result<CallAnswer, String> {
    let host = server_address
        .strip_prefix(ADDRESS_SCHEME)
        .ok_or_else(|| format!("{server_address} is not a web address"))?;
    let mut connection = TcpStream::connect(host).map_err(describe)?;
    let request = render_request(host, call);
    connection.write_all(request.as_bytes()).map_err(describe)?;

    let mut answer_text = String::new();
    connection
        .read_to_string(&mut answer_text)
        .map_err(describe)?;
    read_answer(&answer_text)
}
