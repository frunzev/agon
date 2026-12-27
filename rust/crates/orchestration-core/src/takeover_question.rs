use chrono::{DateTime, Utc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TakeoverQuestion {
    #[default]
    NotAsked,
    Asked {
        copy_saved_at: DateTime<Utc>,
    },
    Confirmed {
        copy_saved_at: DateTime<Utc>,
    },
}

impl TakeoverQuestion {
    #[must_use]
    pub fn ask(self, copy_saved_at: DateTime<Utc>) -> Self {
        if self.is_confirmed() {
            return Self::Confirmed { copy_saved_at };
        }
        Self::Asked { copy_saved_at }
    }

    #[must_use]
    pub fn confirm(self) -> Option<Self> {
        let copy_saved_at = self.copy_saved_at()?;
        Some(Self::Confirmed { copy_saved_at })
    }

    #[must_use]
    pub fn is_confirmed(self) -> bool {
        matches!(self, Self::Confirmed { .. })
    }

    #[must_use]
    pub fn copy_saved_at(self) -> Option<DateTime<Utc>> {
        match self {
            Self::NotAsked => None,
            Self::Asked { copy_saved_at }
            | Self::Confirmed { copy_saved_at } => Some(copy_saved_at),
        }
    }
}
