use agon_shared::ids::RunId;
use reqwest::Method;

use crate::devices::{NodeError, SignedServerClient, encode_path_segment};
use crate::tasks::shared::{
    AnswerPersonStepRequest, OpenPersonStep, PERSON_STEPS, RUN_STEP_ANSWER,
    Run, fill_run_route,
};

const STEP_NAME_MARKER: &str = "{step_name}";

impl SignedServerClient<'_> {
    pub async fn list_person_steps(
        &self,
    ) -> Result<Vec<OpenPersonStep>, NodeError> {
        self.fetch(PERSON_STEPS).await
    }

    pub async fn answer_person_step(
        &self,
        run_id: RunId,
        step_name: &str,
        request: &AnswerPersonStepRequest,
    ) -> Result<Run, NodeError> {
        let encoded_step_name = encode_path_segment(step_name);
        let template =
            RUN_STEP_ANSWER.replace(STEP_NAME_MARKER, &encoded_step_name);
        let path = fill_run_route(&template, run_id);
        self.exchange(Method::POST, &path, request).await
    }
}
