use orchestration_security::sealing::{
    WorkspaceKey, is_sealed_address, is_sealed_name, open_name, open_text,
    seal_address, seal_name, seal_text, split_at_sealed_name,
    split_hidden_part,
};
use proptest::prelude::*;

const NAME_PATTERN: &str = "\\PC{0,60}";
const DEVICE_ID_PATTERN: &str = "[0-9a-f]{32}";
const FOLDER_PATTERN: &str = "(/[A-Za-z0-9_-]{1,12}){1,4}";
const WEB_ADDRESS_PATTERN: &str = "[a-z]{3,10}\\.com/[a-z]{1,9}/[a-z]{1,9}";
const PLAIN_WORDS_PATTERN: &str = "[g-z ]{0,20}";

fn any_address() -> impl Strategy<Value = (String, String)> {
    let web_address =
        WEB_ADDRESS_PATTERN.prop_map(|address| (String::new(), address));
    let folder = (DEVICE_ID_PATTERN, FOLDER_PATTERN)
        .prop_map(|(owner_id, path)| (format!("local:{owner_id}:"), path));
    prop_oneof![web_address, folder]
}

proptest! {
    #[test]
    fn test_seal_name_property_every_key_opens_it_and_no_other(
        name in NAME_PATTERN,
        key_count in 1_usize..4,
    ) {
        let mut keys = Vec::new();
        for _key in 0..key_count {
            keys.push(WorkspaceKey::generate()?);
        }

        let sealed = seal_name(&keys.iter().collect::<Vec<_>>(), &name)?;

        prop_assert!(is_sealed_name(&sealed));
        for key in &keys {
            prop_assert_eq!(&open_name(key, &sealed)?, &name);
        }
        let stranger = WorkspaceKey::generate()?;
        prop_assert!(open_name(&stranger, &sealed).is_err());
    }

    #[test]
    fn test_name_key_property_names_and_contents_never_mix(
        text in NAME_PATTERN,
    ) {
        let key = WorkspaceKey::generate()?;

        let sealed_name = seal_name(&[&key], &text)?;
        let sealed_content = seal_text(&key, &text)?;

        prop_assert!(open_text(&key, &sealed_name).is_err());
        prop_assert!(open_name(&key, &sealed_content).is_err());
    }

    #[test]
    fn test_seal_address_property_only_the_folder_owner_stays_readable(
        (owner, hidden_part) in any_address(),
    ) {
        let key = WorkspaceKey::generate()?;
        let address = format!("{owner}{hidden_part}");

        let sealed = seal_address(&[&key], &address)?;

        prop_assert!(!is_sealed_address(&address));
        prop_assert!(is_sealed_address(&sealed));
        let (sealed_owner, sealed_part) = split_hidden_part(&sealed);
        prop_assert_eq!(sealed_owner, owner);
        prop_assert_eq!(&open_name(&key, sealed_part)?, &hidden_part);
        prop_assert!(!sealed.contains(&hidden_part));
    }

    #[test]
    fn test_split_at_sealed_name_property_finds_the_name_in_a_sentence(
        before in PLAIN_WORDS_PATTERN,
        name in NAME_PATTERN,
        after in PLAIN_WORDS_PATTERN,
        ends_sentence in any::<bool>(),
    ) {
        let key = WorkspaceKey::generate()?;
        let sealed = seal_name(&[&key], &name)?;
        let after = if ends_sentence { format!(".{after}") } else { after };

        let sentence = format!("{before}{sealed}{after}");

        prop_assert_eq!(
            split_at_sealed_name(&sentence),
            Some((before.as_str(), sealed.as_str(), after.as_str()))
        );
        prop_assert_eq!(split_at_sealed_name(&before), None);
    }
}
