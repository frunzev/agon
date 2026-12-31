use agon_modules::tasks::{
    ChatAuthor, ChatMessage, OpenPersonStep, Run, RunnerTarget,
    SendChatMessageRequest, StepStatus, TaskStart,
};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::answer_question::server::server_properties::person_step_tests::{
    PERSON_STEPS_PATH, list_open_steps, reach_the_question,
};
use crate::server::chat_follow_up_properties::follow_up_desk::open_follow_up_desk;
use crate::support::server_properties::branching_fixtures::{
    answer_step, find_step, read_run,
};
use crate::support::server_properties::deletion_fixtures::workspace_path;
use crate::support::server_properties::fixtures::{
    create_project, one_agent_task, save_task,
};
use crate::support::server_properties::follow_up_fixtures::person_message;
use crate::support::server_properties::run_fixtures::run_path;
use crate::support::server_properties::signature_check_fixtures::pair_signer;
use crate::support::server_properties::test_client::{TestServer, block_on};

const REFUSAL_CASES: u32 = 6;
const BLANK_PATTERN: &str = "[ \t\n]{0,6}";
const PERSON_STEP: &str = "approve";
const MOST_PLAIN_RUNS: usize = 3;

fn other_author() -> impl Strategy<Value = ChatAuthor> {
    prop_oneof![Just(ChatAuthor::Agent), Just(ChatAuthor::Tool)]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_answer_person_step_property_a_blank_answer_keeps_the_question(
        blank_answer in BLANK_PATTERN,
    ) {
        let test = TestServer::start();
        let (response, run) = block_on(async {
            let started = reach_the_question(&test).await;
            let owner = &started.account.owner;
            let run = &started.run;
            let response =
                answer_step(&test, owner, run, PERSON_STEP, &blank_answer)
                    .await;
            (response, read_run(&test, &started.account, run).await)
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "an answer cannot be empty"
        );
        let step = find_step(&run, PERSON_STEP);
        prop_assert_eq!(step.status, StepStatus::WaitingForPerson);
    }

    #[test]
    fn test_list_person_steps_property_only_members_see_only_questions(
        plain_run_count in 0..=MOST_PLAIN_RUNS,
    ) {
        let test = TestServer::start();
        let (member_steps, outsider_steps, asking_run) = block_on(async {
            let started = reach_the_question(&test).await;
            let account = &started.account;
            let project = create_project(&test, account).await;
            for _position in 0..plain_run_count {
                let target = RunnerTarget::AnyFreeRunner;
                let task = one_agent_task(project.id, target, None);
                save_task(&test, account, task, TaskStart::Now).await;
            }
            let outsider = pair_signer(&test, account).await.identity;
            let workspace = workspace_path(account.workspace_id);
            let outsider_id = outsider.device_id().0;
            let member_path = format!("{workspace}/devices/{outsider_id}");
            let removed = test.delete(&account.owner, &member_path).await;
            assert_eq!(removed.status, StatusCode::NO_CONTENT);

            let member_steps = list_open_steps(&test, &started).await;
            let outsider_steps: Vec<OpenPersonStep> =
                test.get(&outsider, PERSON_STEPS_PATH).await.json();
            (member_steps, outsider_steps, started.run.id)
        });

        prop_assert_eq!(member_steps.len(), 1);
        prop_assert_eq!(member_steps[0].run_id, asking_run);
        prop_assert_eq!(outsider_steps, Vec::new());
    }

    #[test]
    fn test_send_chat_message_property_a_client_speaks_only_as_the_person(
        author in other_author(),
        position in any::<usize>(),
    ) {
        let (response, run) = block_on(async {
            let desk = open_follow_up_desk().await;
            let run: Run = desk.start().await.json();
            let request = SendChatMessageRequest {
                message: ChatMessage {
                    author,
                    ..person_message(&desk.test, position)
                }, task_proof: None, };
            let path = format!("{}/messages", run_path(&run));
            let owner = &desk.account.owner;
            let response = desk.test.post(owner, &path, &request).await;
            (response, desk.read_run(&run).await)
        });

        prop_assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(
            response.error_message(),
            "a sent message must come from the person"
        );
        prop_assert_eq!(run.chat, Vec::new());
    }
}
