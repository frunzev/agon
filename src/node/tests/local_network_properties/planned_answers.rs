use std::collections::VecDeque;
use std::sync::{Arc, Mutex, PoisonError};

use orchestration_api::routes::{SERVER_GROUP, SERVER_GROUP_REPLICA};

const PATH_END: &str = " HTTP/1.1\r\n";

#[derive(Clone, Debug)]
pub struct PlannedAnswers {
    planned_request: String,
    first_answers: Arc<Mutex<VecDeque<Vec<u8>>>>,
    usual_answer: Vec<u8>,
}

impl PlannedAnswers {
    pub fn same_for_all(answer: &[u8]) -> Self {
        Self::for_first_copies(Vec::new(), answer)
    }

    pub fn for_first_copies(
        first_answers: Vec<Vec<u8>>,
        usual_answer: &[u8],
    ) -> Self {
        let planned_request = SERVER_GROUP_REPLICA.to_owned();
        Self::plan(planned_request, first_answers, usual_answer)
    }

    pub fn for_first_probes(
        first_answers: Vec<Vec<u8>>,
        usual_answer: &[u8],
    ) -> Self {
        let planned_request = format!("{SERVER_GROUP}{PATH_END}");
        Self::plan(planned_request, first_answers, usual_answer)
    }

    fn plan(
        planned_request: String,
        first_answers: Vec<Vec<u8>>,
        usual_answer: &[u8],
    ) -> Self {
        Self {
            planned_request,
            first_answers: Arc::new(Mutex::new(first_answers.into())),
            usual_answer: usual_answer.to_vec(),
        }
    }

    pub fn choose_for(&self, request_bytes: &[u8]) -> Vec<u8> {
        let request_text = String::from_utf8_lossy(request_bytes);
        if !request_text.contains(&self.planned_request) {
            return self.usual_answer.clone();
        }

        let next_answer = self
            .first_answers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front();
        next_answer.unwrap_or_else(|| self.usual_answer.clone())
    }
}
