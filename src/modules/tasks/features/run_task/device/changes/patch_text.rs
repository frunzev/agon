use base64::engine::general_purpose::STANDARD;
use base64::{DecodeError, Engine};

const ENCODED_PATCH_START: &str = "base64:";

#[must_use]
pub fn write_patch_text(patch: Vec<u8>) -> String {
    match String::from_utf8(patch) {
        Ok(patch_text) => patch_text,
        Err(problem) => {
            let encoded_patch = STANDARD.encode(problem.as_bytes());
            format!("{ENCODED_PATCH_START}{encoded_patch}")
        }
    }
}

pub fn read_patch_text(patch_text: &str) -> Result<Vec<u8>, DecodeError> {
    match patch_text.strip_prefix(ENCODED_PATCH_START) {
        Some(encoded_patch) => STANDARD.decode(encoded_patch),
        None => Ok(patch_text.as_bytes().to_vec()),
    }
}
