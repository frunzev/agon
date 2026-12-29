pub const LOCAL_ADDRESS_PREFIX: &str = "local:";
const DEVICE_SEPARATOR: char = ':';

#[must_use]
pub fn split_device_part(address: &str) -> Option<(&str, &str)> {
    address
        .strip_prefix(LOCAL_ADDRESS_PREFIX)?
        .split_once(DEVICE_SEPARATOR)
}

#[must_use]
pub fn is_device_id_text(device_text: &str) -> bool {
    let has_valid_characters = device_text.chars().all(|character| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-'
    });
    !device_text.is_empty() && has_valid_characters
}
