use agon_modules::tasks::{
    ChatAuthor, StepOpening, choose_step_opening, count_answered_messages,
};
use proptest::prelude::*;

use crate::support::runner::assignments::{claude_assignment, follow_up_with};
use crate::support::runner::chat_messages::{
    any_chat_author, chat_message_by,
};
use crate::support::runner::executor_support::RUN_NUMBER;
use crate::support::runner::support::to_case_error;

const STEP_TITLE: &str = "fix-it";

proptest! {
    #[test]
    fn test_choose_step_opening_property_resumes_only_a_kept_follow_up(
        session in proptest::option::of("[a-z0-9-]{1,12}"),
        answered in proptest::option::of(0_usize..5),
        fresh_prompt in "[a-z ]{0,20}",
        untold_sections in proptest::collection::vec("[a-z]{1,9}", 0..3),
    ) {
        let mut assignment = claude_assignment(RUN_NUMBER, STEP_TITLE)
            .map_err(to_case_error)?;
        assignment.run.agent_session.clone_from(&session);
        assignment.follow_up = follow_up_with(answered);

        let opening = choose_step_opening(
            &assignment,
            fresh_prompt.clone(),
            untold_sections.clone(),
        );

        let expected = match (answered, session) {
            (Some(_), Some(session)) => StepOpening::ResumedSession {
                session,
                retold_conversation: fresh_prompt,
                untold_sections,
            },
            _ => StepOpening::FreshPrompt(fresh_prompt),
        };
        prop_assert_eq!(opening, expected);
    }

    #[test]
    fn test_count_answered_messages_property_a_follow_up_sets_the_count(
        authors in proptest::collection::vec(any_chat_author(), 0..8),
        answered in proptest::option::of(0_usize..5),
    ) {
        let mut assignment = claude_assignment(RUN_NUMBER, STEP_TITLE)
            .map_err(to_case_error)?;
        let mut chat = Vec::new();
        for author in &authors {
            chat.push(chat_message_by(*author, "message"));
        }
        assignment.run.chat = chat;
        assignment.follow_up = follow_up_with(answered);

        let counted = count_answered_messages(&assignment);

        let person_messages = authors
            .iter()
            .filter(|author| **author == ChatAuthor::You)
            .count();
        prop_assert_eq!(counted, answered.unwrap_or(person_messages));
    }
}
