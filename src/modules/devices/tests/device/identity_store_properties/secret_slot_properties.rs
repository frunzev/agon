use agon_modules::devices::{
    EncryptedFileIdentityStore, FileIdentityStore, IdentityStore,
};
use agon_shared::encryption::DeviceIdentity;
use proptest::prelude::*;

use crate::device::identity_store_properties::store_desk::{
    AGENT_CREDENTIAL_FILE_NAME, PEER_SECRET_FILE_NAME, PeerSecretBytes,
    STORE_CASE_COUNT, SecretKind, TEST_SERVICE_NAME, create_case_folder,
    credential_strategy, identity_strategy, open_keychain_desk,
    peer_secret_strategy,
};
use crate::support::case_folders::list_file_names;
use crate::support::property_failure::fail;

const IDENTITY_FILE_PATTERN: &str = "[a-z]{1,12}\\.id";
const SEALED_PEER_SECRET_FILE_NAME: &str = "peer-secret.sealed";
const SEALED_AGENT_CREDENTIAL_FILE_NAME: &str = "agent-credential.sealed";
const STORE_KEY_BYTES: [u8; 32] = [7; 32];

#[derive(Debug)]
struct StoredSecrets {
    identity: DeviceIdentity,
    peer_secret: PeerSecretBytes,
    credential: Vec<u8>,
}

fn stored_secrets_strategy() -> impl Strategy<Value = StoredSecrets> {
    (
        identity_strategy(),
        peer_secret_strategy(),
        credential_strategy(),
    )
        .prop_map(|(identity, peer_secret, credential)| StoredSecrets {
            identity,
            peer_secret,
            credential,
        })
}

fn save_every_secret(
    store: &dyn IdentityStore,
    secrets: &StoredSecrets,
) -> Result<(), TestCaseError> {
    store.save_identity(&secrets.identity).map_err(fail)?;
    store.save_peer_secret(&secrets.peer_secret).map_err(fail)?;
    store
        .save_agent_credential(&secrets.credential)
        .map_err(fail)
}

fn sorted_file_names(names: [&str; 3]) -> Vec<String> {
    let mut sorted: Vec<String> = names.map(str::to_owned).to_vec();
    sorted.sort();
    sorted
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STORE_CASE_COUNT))]

    #[test]
    fn test_beside_identity_property_keeps_secrets_next_to_the_identity(
        identity_file_name in IDENTITY_FILE_PATTERN,
        secrets in stored_secrets_strategy(),
    ) {
        let folder = create_case_folder()?;
        let identity_path = folder.path().join(&identity_file_name);
        let store = FileIdentityStore::new(identity_path);

        save_every_secret(&store, &secrets)?;

        let expected = sorted_file_names([
            &identity_file_name,
            PEER_SECRET_FILE_NAME,
            AGENT_CREDENTIAL_FILE_NAME,
        ]);
        prop_assert_eq!(list_file_names(folder.path())?, expected);
    }

    #[test]
    fn test_path_of_property_gives_each_sealed_secret_its_own_file(
        identity_file_name in IDENTITY_FILE_PATTERN,
        secrets in stored_secrets_strategy(),
    ) {
        let folder = create_case_folder()?;
        let identity_path = folder.path().join(&identity_file_name);
        let store =
            EncryptedFileIdentityStore::new(identity_path, &STORE_KEY_BYTES)
                .map_err(fail)?;

        save_every_secret(&store, &secrets)?;

        let expected = sorted_file_names([
            &identity_file_name,
            SEALED_PEER_SECRET_FILE_NAME,
            SEALED_AGENT_CREDENTIAL_FILE_NAME,
        ]);
        prop_assert_eq!(list_file_names(folder.path())?, expected);
        let loaded_credential =
            store.load_agent_credential().map_err(fail)?;
        let saved_credential = Some(&secrets.credential);
        prop_assert_eq!(loaded_credential.as_deref(), saved_credential);
    }

    #[test]
    fn test_name_account_property_keeps_each_secret_in_its_own_account(
        secrets in stored_secrets_strategy(),
    ) {
        let desk = open_keychain_desk(TEST_SERVICE_NAME)?;

        save_every_secret(&desk.store, &secrets)?;

        let identity_bytes = secrets.identity.secret_bytes().to_vec();
        let peer_secret_bytes = secrets.peer_secret.to_vec();
        prop_assert_eq!(
            desk.read_planted(SecretKind::Identity)?,
            Some(identity_bytes)
        );
        prop_assert_eq!(
            desk.read_planted(SecretKind::PeerSecret)?,
            Some(peer_secret_bytes)
        );
        prop_assert_eq!(
            desk.read_planted(SecretKind::AgentCredential)?,
            Some(secrets.credential)
        );
    }
}
