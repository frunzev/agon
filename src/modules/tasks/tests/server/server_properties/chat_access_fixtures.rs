use agon_modules::agents::{RULES, SKILLS};
use agon_modules::devices::{
    ACCOUNTS, AUDIT, DEVICES, EVENTS, SERVER_GROUP, SERVER_GROUP_FILES,
    SERVER_GROUP_REPLICA, StoredState,
};
use agon_modules::projects::PROJECTS;
use agon_modules::tasks::{
    APPROVALS, PERSON_STEPS, RUNNERS, RUNS, Run, SaveTaskRequest,
    SendChatMessageRequest, TASKS, Task, TaskStart, UpdateTaskRequest,
};
use agon_modules::workflows::WORKFLOWS;
use agon_modules::workspaces::WORKSPACES;
use agon_shared::ids::{DeviceId, TaskId, WorkspaceId};
use axum::http::StatusCode;
use proptest::prelude::*;
use proptest::sample::{Index, select, subsequence};

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, list_task_ids, start_task, task_path,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, workspace_task,
};
use crate::support::server_properties::follow_up_fixtures::person_message;
use crate::support::server_properties::helper_device::pair_client;
use crate::support::server_properties::removal_fixtures::revoke;
use crate::support::server_properties::run_fixtures::run_path;
use crate::support::server_properties::run_requests::{
    cancel_run, list_task_runs, retry_run,
};
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::TestServer;

const STARTER_SEED: u8 = 31;
const READER_SEED: u8 = 32;
const MORE_WORKSPACES: [&str; 2] = ["work", "travel"];
pub const CHAT_TITLE: &str = "title of the chat";
pub const CHAT_DETAILS: &str = "first message of the chat";
const LISTS: [&str; 16] = [
    ACCOUNTS,
    APPROVALS,
    AUDIT,
    DEVICES,
    PERSON_STEPS,
    PROJECTS,
    RULES,
    RUNNERS,
    RUNS,
    SERVER_GROUP,
    SERVER_GROUP_FILES,
    SERVER_GROUP_REPLICA,
    SKILLS,
    TASKS,
    WORKFLOWS,
    WORKSPACES,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StarterFate {
    Stays,
    IsRemoved,
    LeavesItsWorkspaces,
    LeavesTheHomeOfTheChat,
}

#[derive(Clone, Debug)]
pub struct ChatPlan {
    pub workspace_count: usize,
    pub starter_positions: Vec<usize>,
    pub reader_positions: Vec<usize>,
    pub chat_position: usize,
    pub starter_fate: StarterFate,
}

impl ChatPlan {
    pub fn opens_for_reader(&self) -> bool {
        let mut shared_positions = self.list_later_starter_positions();
        if shared_positions.is_empty() {
            return self.is_reader_everywhere();
        }
        shared_positions.push(self.chat_position);
        shared_positions
            .iter()
            .all(|position| self.reader_positions.contains(position))
    }

    fn list_later_starter_positions(&self) -> Vec<usize> {
        let mut positions = self.starter_positions.clone();
        match self.starter_fate {
            StarterFate::Stays => {}
            StarterFate::IsRemoved | StarterFate::LeavesItsWorkspaces => {
                positions.clear();
            }
            StarterFate::LeavesTheHomeOfTheChat => {
                positions.retain(|position| *position != self.chat_position);
            }
        }
        positions
    }

    pub fn is_reader_everywhere(&self) -> bool {
        self.reader_positions.len() == self.workspace_count
    }
}

#[derive(Debug)]
pub struct ChatDesk {
    pub test: TestServer,
    pub chat_home: Account,
    pub starter: Account,
    pub reader: Account,
    pub chat: Task,
    pub run: Run,
}

#[derive(Debug, PartialEq)]
pub struct SeenChats {
    pub task_ids: Vec<TaskId>,
    pub runs: Vec<Run>,
    pub task_runs: Vec<Run>,
    pub shown: StatusCode,
}

fn any_positions(
    workspace_count: usize,
    least_count: usize,
) -> impl Strategy<Value = Vec<usize>> {
    let all_positions: Vec<usize> = (0..workspace_count).collect();
    subsequence(all_positions, least_count..=workspace_count)
}

fn any_starter_fate() -> impl Strategy<Value = StarterFate> {
    select(vec![
        StarterFate::Stays,
        StarterFate::IsRemoved,
        StarterFate::LeavesItsWorkspaces,
        StarterFate::LeavesTheHomeOfTheChat,
    ])
}

prop_compose! {
    pub fn any_chat_plan()(
        workspace_count in 1..=MORE_WORKSPACES.len() + 1,
    )(
        workspace_count in Just(workspace_count),
        starter_positions in any_positions(workspace_count, 1),
        reader_positions in any_positions(workspace_count, 0),
        chat_choice in any::<Index>(),
        starter_fate in any_starter_fate(),
    ) -> ChatPlan {
        let chat_position = *chat_choice.get(&starter_positions);
        ChatPlan {
            workspace_count,
            starter_positions,
            reader_positions,
            chat_position,
            starter_fate,
        }
    }
}

fn place_device(
    state: &mut StoredState,
    device_id: &DeviceId,
    workspace_ids: &[WorkspaceId],
    positions: &[usize],
) {
    let device = state
        .devices
        .get_mut(device_id)
        .expect("the device is paired");
    device.workspaces.clear();
    for position in positions {
        device.workspaces.push(workspace_ids[*position]);
    }
}

pub async fn open_chat_desk(plan: &ChatPlan) -> ChatDesk {
    let first_start = TestServer::start();
    let owner = create_account(&first_start).await;
    let mut workspace_ids = vec![owner.workspace_id];
    for name in &MORE_WORKSPACES[..plan.workspace_count - 1] {
        let added_id = create_workspace(&first_start, &owner, name).await;
        workspace_ids.push(added_id);
    }
    let starter =
        pair_client(&first_start, &owner, STARTER_SEED, "starter").await;
    let reader =
        pair_client(&first_start, &owner, READER_SEED, "reader").await;
    let mut test = restart_after_change(&first_start, |state| {
        for (device, positions) in [
            (&starter, &plan.starter_positions),
            (&reader, &plan.reader_positions),
        ] {
            let device_id = device.owner.device_id();
            place_device(state, &device_id, &workspace_ids, positions);
        }
    });

    let chat_home = Account {
        workspace_id: workspace_ids[plan.chat_position],
        ..owner
    };
    let chat = Task {
        title: CHAT_TITLE.to_owned(),
        details: CHAT_DETAILS.to_owned(),
        ..workspace_task(chat_home.workspace_id)
    };
    let mut run = start_task(&test, &starter, chat.clone()).await;
    if plan.starter_fate == StarterFate::IsRemoved {
        revoke(&test, &chat_home, STARTER_SEED).await;
        run = retry_run(&test, &chat_home, &run).await.json();
    } else {
        let later_positions = plan.list_later_starter_positions();
        test = restart_after_change(&test, |state| {
            let starter_id = starter.owner.device_id();
            place_device(state, &starter_id, &workspace_ids, &later_positions);
        });
    }
    ChatDesk {
        test,
        chat_home,
        starter,
        reader,
        chat,
        run,
    }
}

pub async fn read_seen_chats(desk: &ChatDesk, device: &Account) -> SeenChats {
    let test = &desk.test;
    let run_path = run_path(&desk.run);
    SeenChats {
        task_ids: list_task_ids(test, device).await,
        runs: test.get(&device.owner, RUNS).await.json(),
        task_runs: list_task_runs(test, device, desk.chat.id).await,
        shown: test.get(&device.owner, &run_path).await.status,
    }
}

pub async fn read_every_answer(desk: &ChatDesk, device: &Account) -> String {
    let mut paths = LISTS.map(str::to_owned).to_vec();
    paths.push(format!("{EVENTS}?after=0"));
    paths.push(run_path(&desk.run));
    paths.push(format!("{}/runs", task_path(desk.chat.id)));

    let mut answers = String::new();
    for path in paths {
        let answer = desk.test.get(&device.owner, &path).await;
        answers.push_str(&String::from_utf8_lossy(&answer.body));
    }
    answers
}

pub async fn try_every_change(desk: &ChatDesk) -> Vec<StatusCode> {
    let ChatDesk {
        test,
        reader,
        chat,
        run,
        ..
    } = desk;
    let sending = SendChatMessageRequest {
        message: person_message(test, 0),
        task_proof: None,
    };
    let updating = UpdateTaskRequest { task: chat.clone() };
    let saving = SaveTaskRequest {
        task: chat.clone(),
        start: TaskStart::Later,
    };
    let messages_path = format!("{}/messages", run_path(run));
    let chat_path = task_path(chat.id);
    let start_path = format!("{chat_path}/runs");
    let device = &reader.owner;

    let answers = [
        test.post(device, &messages_path, &sending).await,
        cancel_run(test, reader, run).await,
        retry_run(test, reader, run).await,
        cancel_run(test, reader, run).await,
        test.put(device, &chat_path, &updating).await,
        test.post(device, TASKS, &saving).await,
        test.post_empty(device, &start_path).await,
        test.delete(device, &chat_path).await,
    ];
    answers.iter().map(|answer| answer.status).collect()
}
