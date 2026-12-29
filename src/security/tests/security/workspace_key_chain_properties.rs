use orchestration_security::error::SecurityError;
use orchestration_security::identity::KEY_LENGTH;
use orchestration_security::sealing::{
    LONGEST_KEY_CHAIN, WorkspaceKey, WorkspaceKeyChain, seal_text,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::message_strategy;

const LONGEST_SAMPLE_CHAIN: usize = 6;
const LONGEST_TEXT: &str = "\\PC{0,64}";

fn any_chain_bytes() -> impl Strategy<Value = Vec<u8>> {
    (1..=LONGEST_SAMPLE_CHAIN)
        .prop_flat_map(|key_count| vec(any::<u8>(), key_count * KEY_LENGTH))
}

fn read_chain(chain_bytes: &[u8]) -> Result<WorkspaceKeyChain, SecurityError> {
    WorkspaceKeyChain::from_bytes(chain_bytes)
}

fn list_keys(chain_bytes: &[u8]) -> Result<Vec<WorkspaceKey>, SecurityError> {
    let mut keys = Vec::new();
    for key_bytes in chain_bytes.chunks(KEY_LENGTH) {
        keys.push(WorkspaceKey::from_bytes(key_bytes)?);
    }
    Ok(keys)
}

proptest! {
    #[test]
    fn test_from_bytes_property_a_chain_survives_being_written_down(
        chain_bytes in any_chain_bytes(),
    ) {
        let chain = read_chain(&chain_bytes)?;
        let keys = list_keys(&chain_bytes)?;

        prop_assert_eq!(chain.to_bytes().to_vec(), chain_bytes);
        prop_assert_eq!(chain.generation(), keys.len() as u64 - 1);
        prop_assert_eq!(chain.current().to_bytes(), keys[0].to_bytes());
        let first = keys.last().map(WorkspaceKey::to_bytes);
        prop_assert_eq!(Some(chain.first().to_bytes()), first);
    }

    #[test]
    fn test_from_bytes_property_one_old_raw_key_is_a_chain_of_its_own(
        key_bytes in any::<[u8; KEY_LENGTH]>(),
    ) {
        let chain = read_chain(&key_bytes)?;

        prop_assert_eq!(chain.generation(), 0);
        prop_assert_eq!(*chain.current().to_bytes(), key_bytes);
        prop_assert_eq!(*chain.first().to_bytes(), key_bytes);
    }

    #[test]
    fn test_from_bytes_property_other_lengths_are_refused(
        some_bytes in vec(any::<u8>(), 0..KEY_LENGTH * LONGEST_SAMPLE_CHAIN),
    ) {
        let is_chain =
            !some_bytes.is_empty() && some_bytes.len() % KEY_LENGTH == 0;

        prop_assert_eq!(read_chain(&some_bytes).is_ok(), is_chain);
    }

    #[test]
    fn test_from_bytes_property_an_endless_chain_is_refused(
        excess in 1..LONGEST_SAMPLE_CHAIN,
        filling in any::<u8>(),
    ) {
        let longest = vec![filling; LONGEST_KEY_CHAIN * KEY_LENGTH];
        let too_long =
            vec![filling; (LONGEST_KEY_CHAIN + excess) * KEY_LENGTH];

        prop_assert!(read_chain(&longest)?.renew().is_err());
        prop_assert!(read_chain(&too_long).is_err());
    }

    #[test]
    fn test_renew_property_new_key_leads_and_every_known_key_still_opens(
        chain_bytes in any_chain_bytes(),
        text in LONGEST_TEXT,
        contents in message_strategy(),
    ) {
        let known = read_chain(&chain_bytes)?;

        let renewed = known.renew()?;

        prop_assert_eq!(renewed.generation(), known.generation() + 1);
        prop_assert_eq!(renewed.first().to_bytes(), known.first().to_bytes());
        prop_assert!(renewed.continues(&known));
        prop_assert!(!known.continues(&renewed));
        for key in list_keys(&chain_bytes)? {
            let sealed_text = seal_text(&key, &text)?;
            prop_assert_eq!(renewed.open_text(&sealed_text)?, text.clone());
            let sealed = key.encrypt(&contents)?;
            prop_assert_eq!(renewed.decrypt(&sealed)?, contents.clone());
        }
        let new_text = seal_text(renewed.current(), &text)?;
        prop_assert_eq!(renewed.open_text(&new_text)?, text);
        prop_assert!(known.open_text(&new_text).is_err());
        let new_sealed = renewed.current().encrypt(&contents)?;
        prop_assert!(known.decrypt(&new_sealed).is_err());
    }

    #[test]
    fn test_continues_property_a_changed_known_key_breaks_the_chain(
        chain_bytes in any_chain_bytes(),
        position in any::<usize>(),
    ) {
        let renewed = read_chain(&chain_bytes)?.renew()?;
        let mut other_bytes = chain_bytes.clone();
        let changed_position = position % other_bytes.len();
        other_bytes[changed_position] ^= 1;

        let other = read_chain(&other_bytes)?;

        prop_assert!(!renewed.continues(&other));
    }

    #[test]
    fn test_fmt_property_no_key_is_shown(chain_bytes in any_chain_bytes()) {
        let chain = read_chain(&chain_bytes)?;

        let shown = format!("{chain:?}");

        prop_assert!(!shown.chars().any(|shown| shown.is_ascii_digit()));
    }
}
