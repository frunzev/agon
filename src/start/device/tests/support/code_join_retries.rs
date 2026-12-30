use std::time::Duration;

use crate::support::hosting_steps::{
    NO_SERVER_ACCEPTED_CODE, NO_SERVER_ON_NETWORK,
};
use crate::support::waiting::wait_for;

const CODE_JOIN_LIMIT: Duration = Duration::from_secs(90);
const CODE_JOIN_DESCRIPTION: &str = "an app server to accept the code";

fn keep_searching_when_unanswered<Answer>(
    search_outcome: Result<Answer, String>,
) -> Result<Option<Answer>, String> {
    match search_outcome {
        Err(problem)
            if problem == NO_SERVER_ACCEPTED_CODE
                || problem == NO_SERVER_ON_NETWORK =>
        {
            Ok(None)
        }
        finished_search => finished_search.map(Some),
    }
}

pub fn ask_until_a_server_answers<Answer>(
    ask_servers: impl Fn() -> Result<Answer, String>,
) -> Result<Answer, String> {
    wait_for(CODE_JOIN_LIMIT, CODE_JOIN_DESCRIPTION, || {
        keep_searching_when_unanswered(ask_servers())
    })
}
