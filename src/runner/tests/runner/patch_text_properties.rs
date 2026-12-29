use orchestration_runner::patch_text::{read_patch_text, write_patch_text};
use proptest::collection::vec;
use proptest::prelude::*;

const PATCH_START: &str = "diff --git ";
const DAMAGED_PATCH_TEXT: &str = "base64:[^A-Za-z0-9+/=]{1,8}";

proptest! {
    #[test]
    fn test_write_patch_text_property_every_patch_comes_back(
        content in vec(any::<u8>(), 0..64),
    ) {
        let patch = [PATCH_START.as_bytes(), &content].concat();

        let patch_text = write_patch_text(patch.clone());

        prop_assert_eq!(read_patch_text(&patch_text), Ok(patch));
    }

    #[test]
    fn test_write_patch_text_property_readable_patches_stay_readable(
        content in any::<String>(),
    ) {
        let patch = format!("{PATCH_START}{content}");

        let patch_text = write_patch_text(patch.clone().into_bytes());

        prop_assert_eq!(patch_text, patch);
    }

    #[test]
    fn test_read_patch_text_property_damaged_text_is_refused(
        damaged_text in DAMAGED_PATCH_TEXT,
    ) {
        let reading = read_patch_text(&damaged_text);

        prop_assert!(reading.is_err(), "{reading:?}");
    }
}
