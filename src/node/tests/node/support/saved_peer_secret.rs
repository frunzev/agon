use std::path::Path;

use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use orchestration_p2p::endpoint_secret::EndpointSecret;

use super::error_description::describe;

pub fn load_saved_peer_secret(
    identity_path: &Path,
) -> Result<EndpointSecret, String> {
    let store = FileIdentityStore::new(identity_path.to_owned());
    let peer_secret = store.load_peer_secret().map_err(describe)?;
    peer_secret.ok_or_else(|| "no peer secret is saved".to_owned())
}
