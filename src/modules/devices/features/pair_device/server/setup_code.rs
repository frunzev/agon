use std::path::Path;

use agon_shared::encryption::SecurityError;
use subtle::ConstantTimeEq;

use crate::devices::shared::{
    PAIRING_CODE_GROUP_LENGTH, PAIRING_CODE_LENGTH, PairingCode,
};

const PAIRING_CODES_PER_SETUP_CODE: usize = 2;
const SETUP_CODE_LENGTH: usize =
    PAIRING_CODES_PER_SETUP_CODE * PAIRING_CODE_LENGTH;
const EARLIER_SETUP_CODE_LENGTH: usize = 12;
const GROUP_SEPARATOR: char = '-';
const GROUP_SEPARATOR_TEXT: &str = "-";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupCode {
    symbols: String,
}

impl SetupCode {
    pub fn generate() -> Result<Self, SecurityError> {
        let mut symbols = String::new();
        for _part in 0..PAIRING_CODES_PER_SETUP_CODE {
            let part = PairingCode::generate()?;
            symbols.push_str(&String::from(part));
        }
        Ok(Self { symbols })
    }

    pub fn is_earlier_code(text: &str) -> bool {
        let characters = list_code_characters(text);
        characters.len() == EARLIER_SETUP_CODE_LENGTH
            && characters.iter().all(char::is_ascii_alphanumeric)
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let characters = list_code_characters(text);
        if characters.len() != SETUP_CODE_LENGTH {
            return None;
        }
        let mut symbols = String::new();
        for part in characters.chunks(PAIRING_CODE_LENGTH) {
            let part_text: String = part.iter().collect();
            let code = PairingCode::parse(&part_text).ok()?;
            symbols.push_str(&String::from(code));
        }
        Some(Self { symbols })
    }

    #[must_use]
    pub fn display(&self) -> String {
        let characters: Vec<char> = self.symbols.chars().collect();
        let groups: Vec<String> = characters
            .chunks(PAIRING_CODE_GROUP_LENGTH)
            .map(|group| group.iter().collect())
            .collect();
        groups.join(GROUP_SEPARATOR_TEXT)
    }

    #[must_use]
    pub fn matches(&self, offered: &Self) -> bool {
        let expected_bytes = self.symbols.as_bytes();
        let offered_bytes = offered.symbols.as_bytes();
        expected_bytes.ct_eq(offered_bytes).into()
    }
}

fn list_code_characters(text: &str) -> Vec<char> {
    text.chars()
        .filter(|character| {
            *character != GROUP_SEPARATOR && !character.is_whitespace()
        })
        .collect()
}

#[must_use]
pub fn describe_setup_code(
    setup_code: &str,
    saved_in: &Path,
    is_on_terminal: bool,
) -> String {
    if is_on_terminal {
        return format!("account setup code (shown once): {setup_code}");
    }
    format!(
        "account setup code saved in the file {}",
        saved_in.display()
    )
}
