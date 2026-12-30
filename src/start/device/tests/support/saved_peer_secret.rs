use std::path::Path;

use agon_modules::devices::{
    EndpointSecret, FileIdentityStore, IdentityStore,
};

use crate::support::error_description::describe;

pub fn load_saved_peer_secret(
    identity_path: &Path,
) -> Result<EndpointSecret, String> {
    let store = FileIdentityStore::new(identity_path.to_owned());
    let peer_secret = store.load_peer_secret().map_err(describe)?;
    peer_secret.ok_or_else(|| "no peer secret is saved".to_owned())
}
