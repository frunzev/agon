use orchestration_security::pairing::{PAIRING_CODE_LENGTH, PairingCode};
use proptest::collection::vec;
use proptest::prelude::*;

const CODE_SYMBOL_PATTERN: &str = "[0-9A-HJKMNP-TV-Z]";

pub fn displayed_code_strategy() -> impl Strategy<Value = String> {
    vec(CODE_SYMBOL_PATTERN, PAIRING_CODE_LENGTH).prop_filter_map(
        "the symbols are a pairing code",
        |symbols| {
            let code = PairingCode::parse(&symbols.concat()).ok()?;
            Some(code.display())
        },
    )
}
