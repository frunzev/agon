use orchestration_core::attached_files::{
    AttachedFile, clean_file_name, describe_placed_file, read_attached_file,
    shorten_placed_path, write_attached_file,
};
use orchestration_core::identifiers::AttachedFileId;
use proptest::prelude::*;
use uuid::Uuid;

fn any_attached_file() -> impl Strategy<Value = AttachedFile> {
    (any::<u128>(), any::<String>()).prop_map(|(id, name)| AttachedFile {
        id: AttachedFileId(Uuid::from_u128(id)),
        name: clean_file_name(&name),
    })
}

proptest! {
    #[test]
    fn test_clean_file_name_property_is_one_safe_path_part(
        name in prop_oneof![any::<String>(), "[./\\\\]{0,4}"],
    ) {
        let cleaned = clean_file_name(&name);

        prop_assert!(!["", ".", ".."].contains(&cleaned.as_str()));
        prop_assert!(!cleaned.contains(['/', '\\']));
        prop_assert!(!cleaned.chars().any(char::is_control));
        prop_assert_eq!(clean_file_name(&cleaned), cleaned);
    }

    #[test]
    fn test_read_attached_file_property_reads_a_written_reference(
        file in any_attached_file(),
    ) {
        let line = format!("- {} (agon-file:{})", file.name, file.id.0);

        prop_assert_eq!(read_attached_file(&line), Some(file));
    }

    #[test]
    fn test_write_attached_file_property_is_read_back_under_its_heading(
        file in any_attached_file(),
    ) {
        let written = write_attached_file(&file);

        let (heading, line) = written.split_once('\n').unwrap_or_default();
        prop_assert_eq!(heading, "Attached files:");
        prop_assert_eq!(read_attached_file(line), Some(file));
    }

    #[test]
    fn test_read_attached_file_property_refuses_a_path_as_name(
        folder in "[a-z.]{1,8}",
        name in "[a-z.]{1,8}",
        id in any::<u128>(),
    ) {
        let id = Uuid::from_u128(id);
        let line = format!("- {folder}/{name} (agon-file:{id})");

        prop_assert_eq!(read_attached_file(&line), None);
    }

    #[test]
    fn test_describe_placed_file_property_is_no_longer_a_reference(
        name in any::<String>(),
        place in "/[a-z/]{1,20}",
    ) {
        let line = describe_placed_file(&clean_file_name(&name), &place);

        prop_assert!(line.contains(&place));
        prop_assert_eq!(read_attached_file(&line), None);
    }

    #[test]
    fn test_shorten_placed_path_property_only_sent_files_lose_their_folder(
        id in any::<u128>(),
        name in "[a-z ]{1,12}\\.txt",
        folder in "[a-z]{1,8}",
    ) {
        let placed = format!(".agon-files/{}/{name}", Uuid::from_u128(id));
        let other = format!("{folder}/{name}");

        prop_assert_eq!(shorten_placed_path(&placed), &name);
        prop_assert_eq!(shorten_placed_path(&other), &other);
    }
}
