use agon_modules::tasks::{
    APPROVALS, AgentQuestion, ApprovalRequest, CreateApprovalRequest,
    RunEvent, StepStatus, TaskStart,
};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::approve_request::server::finished_run_properties::finished_run_support::list_open_steps;
use crate::server::server_properties::chat_access_fixtures::{
    CHAT_DETAILS, CHAT_TITLE, ChatDesk, ChatPlan, SeenChats, StarterFate,
    any_chat_plan, open_chat_desk, read_every_answer, read_seen_chats,
    try_every_change,
};
use crate::support::server_properties::approval_decisions::{
    any_decision, decide_approval,
};
use crate::support::server_properties::approval_tests::push_action;
use crate::support::server_properties::branching_fixtures::answer_step;
use crate::support::server_properties::claim_fixtures::{claim, pair_runners};
use crate::support::server_properties::deletion_fixtures::list_task_ids;
use crate::support::server_properties::fixtures::{save_task, workspace_task};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::block_on;

const CHAT_CASES: u32 = 12;
const RUNNER_SLOTS: u32 = 1;
const WORD_PATTERN: &str = "[a-z]{1,12}";
const QUESTION_PATTERN: &str = "question [a-z]{4,12}";

async fn claim_chat(desk: &ChatDesk) -> DeviceIdentity {
    let mut runners =
        pair_runners(&desk.test, &desk.chat_home, 1, RUNNER_SLOTS).await;
    let runner = runners.remove(0);
    let claimed = claim(&desk.test, &runner).await;
    assert!(claimed.assignment.is_some(), "the runner gets the chat");
    runner
}

async fn ask_in_chat(desk: &ChatDesk, text: &str) {
    let runner = claim_chat(desk).await;
    let step_name = desk.run.steps[0].name.clone();
    let question = AgentQuestion {
        text: text.to_owned(),
        choices: Vec::new(),
        asked_at: desk.test.now(),
    };
    let events = vec![
        RunEvent::StepStatusChanged {
            step_name: step_name.clone(),
            status: StepStatus::Running,
        },
        RunEvent::QuestionAsked {
            step_name,
            question,
        },
    ];
    let (status, _run) =
        post_events(&desk.test, &runner, &desk.run, events).await;
    assert_eq!(status, StatusCode::OK);
}

async fn request_chat_approval(desk: &ChatDesk) -> ApprovalRequest {
    let runner = claim_chat(desk).await;
    let request = CreateApprovalRequest {
        id: None,
        run_id: Some(desk.run.id),
        action: push_action(),
    };
    let response = desk.test.post(&runner, APPROVALS, &request).await;
    assert_eq!(response.status, StatusCode::CREATED, "{response:?}");
    response.json()
}

fn see_chat(desk: &ChatDesk) -> SeenChats {
    SeenChats {
        task_ids: vec![desk.chat.id],
        runs: vec![desk.run.clone()],
        task_runs: vec![desk.run.clone()],
        shown: StatusCode::OK,
    }
}

fn see_no_chat() -> SeenChats {
    SeenChats {
        task_ids: Vec::new(),
        runs: Vec::new(),
        task_runs: Vec::new(),
        shown: StatusCode::FORBIDDEN,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHAT_CASES))]

    #[test]
    fn test_require_chat_access_property_is_read_in_all_its_workspaces(
        plan in any_chat_plan(),
    ) {
        let (desk, seen) = block_on(async {
            let desk = open_chat_desk(&plan).await;
            let seen = read_seen_chats(&desk, &desk.reader).await;
            (desk, seen)
        });

        let expected = if plan.opens_for_reader() {
            see_chat(&desk)
        } else {
            see_no_chat()
        };
        prop_assert_eq!(seen, expected);
    }

    #[test]
    fn test_require_chat_access_property_stays_open_for_its_starter(
        any_plan in any_chat_plan(),
    ) {
        let plan = ChatPlan {
            starter_fate: StarterFate::Stays,
            ..any_plan
        };
        let (desk, seen) = block_on(async {
            let desk = open_chat_desk(&plan).await;
            let seen = read_seen_chats(&desk, &desk.starter).await;
            (desk, seen)
        });

        prop_assert_eq!(seen, see_chat(&desk));
    }

    #[test]
    fn test_require_chat_access_property_no_answer_tells_others_its_words(
        plan in any_chat_plan(),
        question in QUESTION_PATTERN,
    ) {
        let answers = block_on(async {
            let desk = open_chat_desk(&plan).await;
            ask_in_chat(&desk, &question).await;
            read_every_answer(&desk, &desk.reader).await
        });

        for words in [CHAT_TITLE, CHAT_DETAILS, &question] {
            let is_told = answers.contains(words);
            prop_assert_eq!(is_told, plan.opens_for_reader(), "{}", words);
        }
    }

    #[test]
    fn test_require_chat_access_property_an_unstarted_chat_needs_them_all(
        plan in any_chat_plan(),
    ) {
        let (seen_ids, unstarted_id) = block_on(async {
            let desk = open_chat_desk(&plan).await;
            let chat_home = &desk.chat_home;
            let unstarted = workspace_task(chat_home.workspace_id);
            let unstarted_id = unstarted.id;
            save_task(&desk.test, chat_home, unstarted, TaskStart::Later)
                .await;
            let seen_ids = list_task_ids(&desk.test, &desk.reader).await;
            (seen_ids, unstarted_id)
        });

        let is_seen = seen_ids.contains(&unstarted_id);
        prop_assert_eq!(is_seen, plan.is_reader_everywhere());
    }

    #[test]
    fn test_require_chat_access_property_is_changed_in_all_its_workspaces(
        plan in any_chat_plan(),
    ) {
        let (statuses, state_before, state_after) = block_on(async {
            let desk = open_chat_desk(&plan).await;
            let state_before = read_state(&desk.test);
            let statuses = try_every_change(&desk).await;
            (statuses, state_before, read_state(&desk.test))
        });

        if plan.opens_for_reader() {
            let expected = [
                StatusCode::OK,
                StatusCode::OK,
                StatusCode::OK,
                StatusCode::OK,
                StatusCode::OK,
                StatusCode::OK,
                StatusCode::CREATED,
                StatusCode::CONFLICT,
            ];
            prop_assert_eq!(statuses, expected);
        } else {
            prop_assert_eq!(statuses, [StatusCode::FORBIDDEN; 8]);
            prop_assert_eq!(state_after, state_before);
        }
    }

    #[test]
    fn test_list_open_steps_property_a_chat_asks_who_may_open_it(
        plan in any_chat_plan(),
        question in WORD_PATTERN,
        answer in WORD_PATTERN,
    ) {
        let (open_count, answered) = block_on(async {
            let desk = open_chat_desk(&plan).await;
            ask_in_chat(&desk, &question).await;
            let reader = &desk.reader.owner;
            let open_steps = list_open_steps(&desk.test, reader).await;
            let step_name = &desk.run.steps[0].name;
            let answered =
                answer_step(&desk.test, reader, &desk.run, step_name, &answer)
                    .await;
            (open_steps.len(), answered.status)
        });

        let expected = if plan.opens_for_reader() {
            (1, StatusCode::OK)
        } else {
            (0, StatusCode::FORBIDDEN)
        };
        prop_assert_eq!((open_count, answered), expected);
    }

    #[test]
    fn test_require_approval_access_property_a_chat_asks_who_may_open_it(
        plan in any_chat_plan(),
        decision in any_decision(),
    ) {
        let (listed, approval, decided) = block_on(async {
            let desk = open_chat_desk(&plan).await;
            let approval = request_chat_approval(&desk).await;
            let reader = &desk.reader.owner;
            let listed: Vec<ApprovalRequest> =
                desk.test.get(reader, APPROVALS).await.json();
            let decided =
                decide_approval(&desk.test, reader, &approval, decision)
                    .await;
            (listed, approval, decided)
        });

        let expected = if plan.opens_for_reader() {
            (vec![approval], StatusCode::OK)
        } else {
            (Vec::new(), StatusCode::FORBIDDEN)
        };
        prop_assert_eq!((listed, decided), expected);
    }
}
