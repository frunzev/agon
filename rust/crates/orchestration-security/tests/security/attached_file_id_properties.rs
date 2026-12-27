use orchestration_core::identifiers::AttachedFileId;
use orchestration_security::attached_file_ids::{
    check_attached_file, derive_attached_file_id,
};
use orchestration_security::error::SecurityError;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::{Builder, Variant, Version};

const LONGEST_FILE: usize = 400;

fn any_file() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_FILE)
}

proptest! {
    #[test]
    fn test_derive_attached_file_id_property_is_a_version_8_id(
        sealed_contents in any_file(),
    ) {
        let file_id = derive_attached_file_id(&sealed_contents);

        prop_assert_eq!(file_id.0.get_version(), Some(Version::Custom));
        prop_assert_eq!(file_id.0.get_variant(), Variant::RFC4122);
        let checked = check_attached_file(file_id, &sealed_contents);
        prop_assert_eq!(checked, Ok(()));
    }

    #[test]
    fn test_check_attached_file_property_other_contents_are_refused(
        sealed_contents in any_file(),
        other_contents in any_file(),
    ) {
        prop_assume!(sealed_contents != other_contents);
        let file_id = derive_attached_file_id(&sealed_contents);

        prop_assert_eq!(
            check_attached_file(file_id, &other_contents),
            Err(SecurityError::AttachedFileMismatch)
        );
    }

    #[test]
    fn test_check_attached_file_property_one_changed_byte_is_refused(
        sealed_contents in vec(any::<u8>(), 1..LONGEST_FILE),
        place in any::<prop::sample::Index>(),
        change in 1_u8..,
    ) {
        let file_id = derive_attached_file_id(&sealed_contents);
        let mut changed_contents = sealed_contents;
        let changed_place = place.index(changed_contents.len());
        changed_contents[changed_place] ^= change;

        prop_assert_eq!(
            check_attached_file(file_id, &changed_contents),
            Err(SecurityError::AttachedFileMismatch)
        );
    }

    #[test]
    fn test_check_attached_file_property_older_ids_still_open(
        random_bytes in any::<[u8; 16]>(),
        sealed_contents in any_file(),
    ) {
        let older_id = Builder::from_random_bytes(random_bytes).into_uuid();

        prop_assert_eq!(
            check_attached_file(AttachedFileId(older_id), &sealed_contents),
            Ok(())
        );
    }
}
