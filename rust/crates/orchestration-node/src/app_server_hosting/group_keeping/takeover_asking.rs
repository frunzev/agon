use std::sync::{Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, Utc};
use orchestration_core::takeover_question::TakeoverQuestion;

use crate::node_error::NodeError;

#[derive(Debug, Default)]
pub(crate) struct TakeoverAsking {
    question: Mutex<TakeoverQuestion>,
}

impl TakeoverAsking {
    pub(crate) fn read(&self) -> TakeoverQuestion {
        *self.lock_question()
    }

    pub(super) fn ask(
        &self,
        copy_saved_at: DateTime<Utc>,
    ) -> TakeoverQuestion {
        let mut question = self.lock_question();
        *question = question.ask(copy_saved_at);
        *question
    }

    pub(crate) fn withdraw(&self) {
        *self.lock_question() = TakeoverQuestion::default();
    }

    pub(crate) fn confirm(&self) -> Result<(), NodeError> {
        let mut question = self.lock_question();
        *question = question.confirm().ok_or(NodeError::NoCopyWaiting)?;
        Ok(())
    }

    fn lock_question(&self) -> MutexGuard<'_, TakeoverQuestion> {
        self.question.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
