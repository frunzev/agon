#![cfg(target_os = "macos")]

use thiserror::Error;
use zeroize::Zeroizing;

pub const STORE_KEY_LENGTH: usize = 32;
const LARGEST_KEY_HANDLE: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum SecureEnclaveError {
    #[error("the Secure Enclave made no key")]
    KeyNotMade,
    #[error("the Secure Enclave of this Mac cannot use the key")]
    KeyNotUsable,
}

unsafe extern "C" {
    fn secure_enclave_is_available() -> bool;
    fn secure_enclave_make_key(key_handle: *mut u8, capacity: isize) -> isize;
    fn secure_enclave_derive_store_key(
        key_handle: *const u8,
        key_handle_length: isize,
        store_key: *mut u8,
    ) -> bool;
}

#[must_use]
pub fn is_secure_enclave_available() -> bool {
    unsafe { secure_enclave_is_available() }
}

pub fn make_enclave_key() -> Result<Vec<u8>, SecureEnclaveError> {
    let mut key_handle = vec![0_u8; LARGEST_KEY_HANDLE];
    let capacity = key_handle.len().cast_signed();
    let made_length =
        unsafe { secure_enclave_make_key(key_handle.as_mut_ptr(), capacity) };
    if made_length <= 0 {
        return Err(SecureEnclaveError::KeyNotMade);
    }
    key_handle.truncate(made_length.cast_unsigned());
    Ok(key_handle)
}

pub fn derive_store_key(
    key_handle: &[u8],
) -> Result<Zeroizing<[u8; STORE_KEY_LENGTH]>, SecureEnclaveError> {
    let mut store_key = Zeroizing::new([0_u8; STORE_KEY_LENGTH]);
    let is_derived = unsafe {
        secure_enclave_derive_store_key(
            key_handle.as_ptr(),
            key_handle.len().cast_signed(),
            store_key.as_mut_ptr(),
        )
    };
    if !is_derived {
        return Err(SecureEnclaveError::KeyNotUsable);
    }
    Ok(store_key)
}
