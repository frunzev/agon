use std::error::Error;

use super::refusal::Refusal;
use crate::names::NameProblem;

pub trait InputProblem: Error {
    fn refusal(&self) -> Refusal {
        Refusal::Invalid(self.to_string())
    }
}

impl InputProblem for NameProblem {}
