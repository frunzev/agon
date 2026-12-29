use agon_shared::refusals::{InputProblem, Refusal};

use crate::run_lifecycle::RunProblem;

impl InputProblem for RunProblem {
    fn refusal(&self) -> Refusal {
        match self {
            Self::RunAlreadyFinished => Refusal::Conflict(self.to_string()),
            _ => Refusal::Invalid(self.to_string()),
        }
    }
}
