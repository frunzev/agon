use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;

use chrono::{DateTime, Utc};
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::request_signing::{
    DEVICE_ID_HEADER, NONCE_HEADER, RequestHeaderValues, SIGNATURE_HEADER,
    TIMESTAMP_HEADER, sign_request,
};
use serde_json::Value;

use crate::fleet_text::describe;

pub const TASK_LIST_PATH: &str = "/tasks";
pub const NEXT_RUN_PATH: &str = "/runners/claim";
pub const READING_METHOD: &str = "GET";
pub const CLAIMING_METHOD: &str = "POST";
const ADDRESS_SCHEME: &str = "http://";
const IDENTITY_FILE_NAME: &str = "device-identity.key";
const ANSWER_SEPARATOR: &str = "\r\n\r\n";
const SUCCESS_STATUSES: std::ops::Range<u16> = 200..300;

#[derive(Clone, Debug)]
pub struct SignedCall {
    pub method: &'static str,
    pub path: &'static str,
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

pub fn read_device_identity(
    data_folder: &Path,
) -> Result<DeviceIdentity, String> {
    let secret =
        fs::read(data_folder.join(IDENTITY_FILE_NAME)).map_err(describe)?;
    DeviceIdentity::from_secret_bytes(&secret).map_err(describe)
}

pub fn sign_call(
    identity: &DeviceIdentity,
    method: &'static str,
    path: &'static str,
    signed_at: DateTime<Utc>,
) -> Result<SignedCall, String> {
    let signature = sign_request(identity, method, path, signed_at, &[])
        .map_err(describe)?;
    Ok(SignedCall {
        method,
        path,
        headers: signature.to_header_values(),
    })
}

fn render_request(host: &str, call: &SignedCall) -> String {
    let headers = &call.headers;
    format!(
        "{} {} HTTP/1.1\r\nhost: {host}\r\n{DEVICE_ID_HEADER}: {}\r\n\
         {TIMESTAMP_HEADER}: {}\r\n{NONCE_HEADER}: {}\r\n\
         {SIGNATURE_HEADER}: {}\r\ncontent-length: 0\r\n\
         connection: close\r\n\r\n",
        call.method,
        call.path,
        headers.device_id,
        headers.timestamp,
        headers.nonce,
        headers.signature,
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
