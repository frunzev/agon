use axum::http::{Method, StatusCode};
use orchestration_api::catalog::{
    SaveRuleRequest, SaveSkillRequest, SaveWorkflowRequest,
};
use orchestration_api::routes::{RULES, SKILLS, WORKFLOWS};
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::scope::{ProjectScope, Scope, WorkspaceScope};
use orchestration_security::identity::DeviceIdentity;

use crate::library_access_fixtures::{
    Library, ScopePick, is_only_for_own, without_projects,
};
use crate::library_fixtures::{rule_path, skill_path};
use crate::saved_state::read_state;
use crate::test_client::{TestServer, encode_json};

pub const KINDS: usize = 3;
pub const WORKFLOW: usize = 2;

#[derive(Debug, PartialEq, Eq)]
pub struct Attempt {
    pub status: StatusCode,
    pub changed_state: bool,
}

pub fn accepted_with(status: StatusCode) -> Attempt {
    Attempt {
        status,
        changed_state: true,
    }
}

pub fn refused_with(status: StatusCode) -> Attempt {
    Attempt {
        status,
        changed_state: false,
    }
}

pub fn expect_attempt(pick: ScopePick, accepted: StatusCode) -> Attempt {
    if is_only_for_own(pick) {
        return accepted_with(accepted);
    }
    refused_with(StatusCode::FORBIDDEN)
}

pub fn expect_attempts(
    pick: ScopePick,
    accepted: [StatusCode; KINDS],
) -> [Attempt; KINDS] {
    let [skill, rule, workflow] = accepted;
    [
        expect_attempt(pick, skill),
        expect_attempt(pick, rule),
        expect_attempt(without_projects(pick), workflow),
    ]
}

pub fn only_for(workspace_id: WorkspaceId) -> Scope {
    Scope {
        workspaces: WorkspaceScope::OnlyWorkspaces {
            workspaces: vec![workspace_id],
        },
        projects: ProjectScope::AllProjects,
    }
}

pub fn workflow_path(library: &Library) -> String {
    format!("{WORKFLOWS}/{}", library.workflow.id.0)
}

pub fn list_paths_of_kinds() -> [String; KINDS] {
    [SKILLS, RULES, WORKFLOWS].map(str::to_owned)
}

pub fn list_paths_of_items(library: &Library) -> [String; KINDS] {
    [
        skill_path(library.skill.id),
        rule_path(library.rule.id),
        workflow_path(library),
    ]
}

pub async fn send_attempt(
    test: &TestServer,
    sender: &DeviceIdentity,
    method: Method,
    path: &str,
    body: Vec<u8>,
) -> Attempt {
    let before = read_state(test);
    let response = test.send_signed(sender, method, path, body).await;
    Attempt {
        status: response.status,
        changed_state: read_state(test) != before,
    }
}

pub async fn send_library(
    test: &TestServer,
    sender: &DeviceIdentity,
    method: Method,
    paths: [String; KINDS],
    library: &Library,
) -> Vec<Attempt> {
    let skill = SaveSkillRequest {
        skill: library.skill.clone(),
    };
    let rule = SaveRuleRequest {
        rule: library.rule.clone(),
    };
    let workflow = SaveWorkflowRequest {
        workflow: library.workflow.clone(),
    };
    let bodies = [
        encode_json(&skill),
        encode_json(&rule),
        encode_json(&workflow),
    ];

    let mut attempts = Vec::new();
    for (path, body) in paths.iter().zip(bodies) {
        let attempt = send_attempt(test, sender, method.clone(), path, body);
        attempts.push(attempt.await);
    }
    attempts
}
