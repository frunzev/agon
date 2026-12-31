mod canonical_message;
mod identity;
mod random_source;
mod request_signing;
mod sealed_box;
mod sealed_name;
#[cfg(feature = "server")]
mod sealed_names;
mod sealed_text;
mod security_error;
mod shown_content;
mod signed_item;
mod workspace_key;
mod workspace_key_chain;

pub use canonical_message::{encode_canonical_message, encode_timestamp};
pub use identity::{
    DeviceIdentity, ENDPOINT_PUBLIC_KEY_LENGTH, IDENTITY_SECRET_LENGTH,
    KEY_LENGTH, PublicIdentity, device_id_for, verify_signature,
};
pub use random_source::random_bytes;
pub use request_signing::{
    REQUEST_NONCE_LENGTH, REQUEST_TIMESTAMP_WINDOW, RequestHeaderValues,
    RequestNonce, RequestReceiver, RequestSignature, sign_request,
    verify_request,
};
pub use sealed_box::{open_sealed, seal_for};
pub use sealed_name::{
    is_sealed_address, is_sealed_name, open_name, seal_address, seal_name,
    split_at_sealed_name, split_hidden_part,
};
#[cfg(feature = "server")]
pub use sealed_names::{takes_sealed_address, takes_sealed_name};
pub use sealed_text::{
    SEALED_TEXT_PREFIX, only_adds_copies, open_text, seal_shared_text,
    seal_text, share_sealed_text,
};
pub use security_error::{AuditChainProblem, SecurityError};
pub use shown_content::fingerprint_shown_content;
pub use signed_item::{ItemProof, SignedItem, prove_item, verify_item};
pub use workspace_key::WorkspaceKey;
pub use workspace_key_chain::{LONGEST_KEY_CHAIN, WorkspaceKeyChain};
