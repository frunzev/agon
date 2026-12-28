use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use orchestration_api::routes::SERVER_GROUP_REPLICA;

#[derive(Clone, Debug)]
pub struct PlannedAnswers {
    first_copy_answers: Arc<Mutex<VecDeque<Vec<u8>>>>,
    usual_answer: &'static [u8],
}

impl PlannedAnswers {
    pub fn same_for_all(answer: &'static [u8]) -> Self {
        Self::for_first_copies(Vec::new(), answer)
    }

    pub fn for_first_copies(
        first_copy_answers: Vec<Vec<u8>>,
        usual_answer: &'static [u8],
    ) -> Self {
        Self {
            first_copy_answers: Arc::new(Mutex::new(
                first_copy_answers.into(),
            )),
            usual_answer,
        }
    }

    pub fn choose_for(&self, request_bytes: &[u8]) -> Vec<u8> {
        let request_text = String::from_utf8_lossy(request_bytes);
        if !request_text.contains(SERVER_GROUP_REPLICA) {
            return self.usual_answer.to_vec();
        }

        let next_copy_answer = self
            .first_copy_answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front();
        next_copy_answer.unwrap_or_else(|| self.usual_answer.to_vec())
    }
}
