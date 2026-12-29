use zeroize::Zeroizing;

use crate::error::SecurityError;
use crate::identity::KEY_LENGTH;
use crate::sealing::sealed_name::open_name;
use crate::sealing::sealed_text::open_text;
use crate::sealing::workspace_key::WorkspaceKey;

pub const LONGEST_KEY_CHAIN: usize = 1024;

#[derive(Debug)]
pub struct WorkspaceKeyChain {
    current: WorkspaceKey,
    earlier: Vec<WorkspaceKey>,
}

impl From<WorkspaceKey> for WorkspaceKeyChain {
    fn from(only_key: WorkspaceKey) -> Self {
        Self {
            current: only_key,
            earlier: Vec::new(),
        }
    }
}

impl WorkspaceKeyChain {
    pub fn begin() -> Result<Self, SecurityError> {
        Ok(Self::from(WorkspaceKey::generate()?))
    }

    pub fn from_bytes(chain_bytes: &[u8]) -> Result<Self, SecurityError> {
        let (newest_first, rest) = chain_bytes.as_chunks::<KEY_LENGTH>();
        if !rest.is_empty() || newest_first.len() > LONGEST_KEY_CHAIN {
            return Err(SecurityError::InvalidKey);
        }
        let (current, earlier) = newest_first
            .split_first()
            .ok_or(SecurityError::InvalidKey)?;
        let mut earlier_keys = Vec::new();
        for key_bytes in earlier {
            earlier_keys.push(WorkspaceKey::from_bytes(key_bytes)?);
        }
        Ok(Self {
            current: WorkspaceKey::from_bytes(current)?,
            earlier: earlier_keys,
        })
    }

    #[must_use]
    pub fn to_bytes(&self) -> Zeroizing<Vec<u8>> {
        let key_count = self.newest_first().count();
        let mut chain_bytes =
            Zeroizing::new(Vec::with_capacity(key_count * KEY_LENGTH));
        for key in self.newest_first() {
            chain_bytes.extend_from_slice(key.to_bytes().as_ref());
        }
        chain_bytes
    }

    pub fn renew(&self) -> Result<Self, SecurityError> {
        let new_key = WorkspaceKey::generate()?.to_bytes();
        let known_keys = self.to_bytes();
        let longer_chain = Zeroizing::new(
            [new_key.as_slice(), known_keys.as_slice()].concat(),
        );
        Self::from_bytes(&longer_chain)
    }

    #[must_use]
    pub fn current(&self) -> &WorkspaceKey {
        &self.current
    }

    #[must_use]
    pub fn first(&self) -> &WorkspaceKey {
        self.earlier.last().unwrap_or(&self.current)
    }

    #[must_use]
    pub fn generation(&self) -> u64 {
        self.earlier.len() as u64
    }

    #[must_use]
    pub fn continues(&self, known: &Self) -> bool {
        self.to_bytes().ends_with(&known.to_bytes())
    }

    pub fn decrypt(&self, encrypted: &[u8]) -> Result<Vec<u8>, SecurityError> {
        self.try_newest_first(|key| key.decrypt(encrypted))
    }

    pub fn open_text(
        &self,
        sealed_text: &str,
    ) -> Result<String, SecurityError> {
        self.try_newest_first(|key| open_text(key, sealed_text))
    }

    pub fn open_name(
        &self,
        sealed_name: &str,
    ) -> Result<String, SecurityError> {
        self.try_newest_first(|key| open_name(key, sealed_name))
    }

    fn try_newest_first<Opened>(
        &self,
        open: impl Fn(&WorkspaceKey) -> Result<Opened, SecurityError>,
    ) -> Result<Opened, SecurityError> {
        let mut opening = Err(SecurityError::DecryptionFailed);
        for key in self.newest_first() {
            opening = open(key);
            if opening.is_ok() {
                break;
            }
        }
        opening
    }

    fn newest_first(&self) -> impl Iterator<Item = &WorkspaceKey> {
        std::iter::once(&self.current).chain(&self.earlier)
    }
}
