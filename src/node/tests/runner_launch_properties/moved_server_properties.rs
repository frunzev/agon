use std::sync::Arc;
use std::thread;
use std::time::Duration;

use agon_shared::ids::AttachedFileId;
use orchestration_api::work::{
    CreateApprovalRequest, RepositoryAccessRequest, StepInWork,
};
use orchestration_core::approval::ApprovalAction;
use orchestration_node::node::Node;
use orchestration_node::runner_bridge::NodeRunnerServer;
use orchestration_node::server_address::ServerAddress;
use orchestration_runner::runner_server::{
    HeldStepMessages, RunnerServer, ServerError,
};
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::support::command_builders::{PreparedWorkspace, prepare_workspace};
use crate::support::runner_access::{
    ClaimedRun, claim_task_with, started_task_command,
};
use crate::support::shown_approvals::decide_as_shown;
use crate::support::test_device::{describe, fail, read_text};
use crate::support::waiting::wait_for;

const MOVE_CASES: u32 = 2;
const NO_SHRINKING: u32 = 0;
const MOST_BYTES: usize = 64;
const OUTAGE_TIME: Duration = Duration::from_millis(700);
const ANSWER_LIMIT: Duration = Duration::from_secs(20);
const REPOSITORY: &str = "github.com/acme/app";
const ASKED_BEFORE: &str = "agent/asked-before";
const ASKED_MEANWHILE: &str = "agent/asked-meanwhile";

#[derive(Clone, Debug)]
struct StepQuestions {
    runner: Arc<NodeRunnerServer>,
    step: StepInWork,
    access: RepositoryAccessRequest,
    file_id: AttachedFileId,
    contents: Vec<u8>,
}

#[derive(Debug, PartialEq)]
struct StepAnswers {
    access: Result<(), ServerError>,
    messages: Result<HeldStepMessages, ServerError>,
    file_contents: Result<Vec<u8>, ServerError>,
    has_saved_file: bool,
}

#[derive(Debug)]
struct MovingDesk {
    prepared: PreparedWorkspace,
    node: Arc<Node>,
    runtime: Runtime,
    questions: StepQuestions,
}

async fn ask_everything(questions: StepQuestions) -> StepAnswers {
    let runner = &questions.runner;
    let run_id = questions.step.run_id;
    let (access, messages, file_contents, saved_file) = tokio::join!(
        runner.check_repository_access(run_id, &questions.access),
        runner.read_user_messages(&questions.step),
        runner.read_attached_file(run_id, questions.file_id),
        runner.save_attached_file(run_id, &questions.contents),
    );
    StepAnswers {
        access,
        messages,
        file_contents,
        has_saved_file: saved_file.is_ok(),
    }
}

fn open_moving_desk(
    message: &str,
    contents: Vec<u8>,
) -> Result<MovingDesk, String> {
    let prepared = prepare_workspace()?;
    let node = prepared.device.open_node()?;
    let runner = Arc::new(NodeRunnerServer::new(Arc::clone(&node)));
    let command = started_task_command(&prepared, "work on");
    let ClaimedRun {
        prepared,
        runner,
        runtime,
        assignment,
    } = claim_task_with(runner, prepared, &command)?;

    let step = assignment.step_in_work();
    prepared.device.run(&json!({
        "command": "send_chat_message",
        "workspace_id": prepared.workspace_id,
        "run_id": step.run_id,
        "text": message,
    }))?;
    let saving = runner.save_attached_file(step.run_id, &contents);
    let file_id = runtime.block_on(saving).map_err(describe)?;
    let access = RepositoryAccessRequest {
        step_name: step.step_name.clone(),
        run_token: assignment.run_token.unwrap_or_default(),
        repository_address: REPOSITORY.to_owned(),
    };
    Ok(MovingDesk {
        prepared,
        node,
        runtime,
        questions: StepQuestions {
            runner,
            step,
            access,
            file_id,
            contents,
        },
    })
}

impl MovingDesk {
    fn start_asking(&self) -> JoinHandle<StepAnswers> {
        self.runtime.spawn(ask_everything(self.questions.clone()))
    }

    fn start_waiting_for_decision(&self, branch: &str) -> JoinHandle<String> {
        let runner = Arc::clone(&self.questions.runner);
        let request = CreateApprovalRequest {
            id: None,
            run_id: Some(self.questions.step.run_id),
            action: ApprovalAction::PushCommits {
                repository: REPOSITORY.to_owned(),
                branch: branch.to_owned(),
                commits: vec![branch.to_owned()],
            },
        };
        self.runtime.spawn(async move {
            let decision = runner.request_approval_decision(&request).await;
            format!("{decision:?}")
        })
    }

    fn wait_for_approval(&self, branch: &str) -> Result<String, String> {
        wait_for(ANSWER_LIMIT, "the approval", || {
            let list = json!({ "command": "list_approvals" });
            let listed = self.prepared.device.run(&list)?;
            for entry in listed["approvals"].as_array().into_iter().flatten() {
                if entry["approval"]["action"]["branch"] == branch {
                    return read_text(entry, "/approval/id").map(Some);
                }
            }
            Ok(None)
        })
    }

    fn decide(&self, branch: &str, decision: &str) -> Result<(), String> {
        let approval_id = self.wait_for_approval(branch)?;
        let device = &self.prepared.device;
        decide_as_shown(
            |command| device.run(command),
            &approval_id,
            decision,
        )?;
        Ok(())
    }

    fn move_server(&mut self) -> Result<(), String> {
        let new_address = self.prepared.server.start_elsewhere()?;
        let new_address =
            ServerAddress::parse(&new_address).map_err(describe)?;
        let moved_server = self
            .node
            .connect_to_server(&new_address)
            .map_err(describe)?;
        self.node
            .remember_app_server(&moved_server)
            .map_err(describe)?;
        self.prepared.device.restart()
    }

    fn finish<Answer>(
        &self,
        asking: JoinHandle<Answer>,
    ) -> Result<Answer, String> {
        let bounded = async { timeout(ANSWER_LIMIT, asking).await };
        let finished = self.runtime.block_on(bounded);
        let joined =
            finished.map_err(|_| "the call never ended".to_owned())?;
        joined.map_err(describe)
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: MOVE_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_retry_in_new_sessions_property_every_call_finds_a_moved_server(
        message in "[a-z]{1,12}",
        contents in vec(any::<u8>(), 1..MOST_BYTES),
    ) {
        let mut desk =
            open_moving_desk(&message, contents).map_err(fail)?;
        let asked_before = desk.start_waiting_for_decision(ASKED_BEFORE);
        desk.wait_for_approval(ASKED_BEFORE).map_err(fail)?;
        let answers = desk.finish(desk.start_asking()).map_err(fail)?;

        desk.prepared.server.stop().map_err(fail)?;
        let asked_meanwhile = desk.start_waiting_for_decision(ASKED_MEANWHILE);
        let asking = desk.start_asking();
        thread::sleep(OUTAGE_TIME);
        desk.move_server().map_err(fail)?;

        let answers_after_the_move = desk.finish(asking).map_err(fail)?;
        prop_assert_eq!(answers_after_the_move, answers);
        desk.decide(ASKED_BEFORE, "approved").map_err(fail)?;
        desk.decide(ASKED_MEANWHILE, "denied").map_err(fail)?;
        let first = desk.finish(asked_before).map_err(fail)?;
        let second = desk.finish(asked_meanwhile).map_err(fail)?;
        prop_assert!(first.contains("Approved"), "{}", first);
        prop_assert!(second.contains("Denied"), "{}", second);
    }
}
