use std::borrow::Cow;

use agon_shared::texts::mend_cut_json_characters;
use proptest::collection::vec;
use proptest::prelude::*;

const WHOLE_CHARACTER: &str = "\\ud83d\\ude00";

fn any_unit() -> impl Strategy<Value = u16> {
    prop_oneof![0xd800..=0xdfff_u16, 0x20..=0x7e_u16, any::<u16>()]
}

fn write_escapes(units: &[u16]) -> String {
    let escapes: Vec<String> =
        units.iter().map(|unit| format!("\\u{unit:04x}")).collect();
    escapes.concat()
}

proptest! {
    #[test]
    fn test_mend_cut_json_characters_property_only_halves_are_replaced(
        units in vec(any_unit(), 0..12),
        before in "\\PC{0,8}",
    ) {
        let before = serde_json::to_string(&before)?;
        let opening = before.strip_suffix('"').unwrap_or_default();
        let line = format!("{opening}{}\"", write_escapes(&units));

        let mended = mend_cut_json_characters(&line);

        let read: String = serde_json::from_str(&mended)?;
        let plain: String = serde_json::from_str(&format!("{opening}\""))?;
        let expected = plain + &String::from_utf16_lossy(&units);
        prop_assert_eq!(read, expected);
    }

    #[test]
    fn test_mend_cut_json_characters_property_readable_lines_stay(
        text in any::<String>(),
    ) {
        let written = serde_json::to_string(&text)?;
        for line in [&written, &format!("{written}{WHOLE_CHARACTER}")] {
            let mended = mend_cut_json_characters(line);

            prop_assert!(matches!(mended, Cow::Borrowed(_)));
            prop_assert_eq!(&mended, line);
        }
    }
}
