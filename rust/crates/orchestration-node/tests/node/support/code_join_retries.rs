use std::time::Duration;

use super::hosting_steps::NO_SERVER_ACCEPTED_CODE;
use super::waiting::wait_for;

const CODE_JOIN_LIMIT: Duration = Duration::from_secs(90);
const CODE_JOIN_DESCRIPTION: &str = "an app server to accept the code";
const BOARD_ANSWER_DESCRIPTION: &str = "the public record board to answer";
const BOARD_SILENCE: &str = "the public record board could not be reached";

fn keep_searching_when_unanswered<Answer>(
    search_outcome: Result<Answer, String>,
) -> Result<Option<Answer>, String> {
    match search_outcome {
        Err(problem) if problem == NO_SERVER_ACCEPTED_CODE => Ok(None),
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

pub fn ask_until_the_board_answers<Answer>(
    ask_board: impl Fn() -> Result<Answer, String>,
) -> Result<Answer, String> {
    wait_for(CODE_JOIN_LIMIT, BOARD_ANSWER_DESCRIPTION, || {
        let answer = ask_board();
        let is_silent = matches!(
            &answer,
            Err(problem) if problem.contains(BOARD_SILENCE)
        );
        Ok((!is_silent).then_some(answer))
    })?
}
