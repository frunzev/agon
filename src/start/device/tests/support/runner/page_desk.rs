use std::path::{Path, PathBuf};
use std::sync::Mutex;

use agon_modules::tasks::ServerError;

use crate::support::runner::support::hold;

#[derive(Debug, Default)]
pub struct PageDesk {
    refusal: Option<String>,
    opened: Mutex<Vec<PathBuf>>,
}

impl PageDesk {
    pub fn refusing(reason: &str) -> Self {
        Self {
            refusal: Some(reason.to_owned()),
            opened: Mutex::default(),
        }
    }

    pub fn open(&self, page: &Path) -> Result<(), ServerError> {
        if let Some(reason) = self.refusal.clone() {
            return Err(ServerError { reason });
        }
        hold(&self.opened).push(page.to_path_buf());
        Ok(())
    }

    pub fn opened(&self) -> Vec<PathBuf> {
        hold(&self.opened).clone()
    }
}
