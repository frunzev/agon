use super::sealed_name::{is_sealed_address, is_sealed_name};

const LONGEST_SEALED_NAME: usize = 32 * 1024;

#[must_use]
pub fn takes_sealed_name(name: &str) -> bool {
    name.len() <= LONGEST_SEALED_NAME && is_sealed_name(name)
}

#[must_use]
pub fn takes_sealed_address(address: &str) -> bool {
    address.len() <= LONGEST_SEALED_NAME && is_sealed_address(address)
}
