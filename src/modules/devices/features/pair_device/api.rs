mod rules;

#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::{
    PAIRING_COMMAND_NAMES, forget_this_device, handle_pairing_command,
    read_introduction, register_this_device, require_asked_device,
    write_introduction,
};
#[cfg(feature = "server")]
pub use server::{SetupCode, answer_requests, describe_setup_code};

pub use rules::{
    PAIRING_COMMITMENT_LENGTH, PAIRING_NONCE_LENGTH, commit_to_approver_nonce,
    generate_pairing_nonce, verify_approver_commitment,
};
