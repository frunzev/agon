use agon_modules::agents::{
    RULES, Rule, SKILLS, SaveRuleRequest, SaveSkillRequest,
    SetRuleEnabledRequest, Skill,
};
use agon_modules::tasks::RunnerTarget;
use agon_modules::workflows::{
    SaveWorkflowRequest, SignWorkflowRequest, WORKFLOWS, Workflow,
    WorkflowListing, sign_workflow,
};
use agon_shared::ids::{ProjectId, RuleId, SkillId, WorkflowId, WorkspaceId};
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use axum::http::StatusCode;
use chrono::Utc;
use proptest::option;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::deletion_fixtures::save_project_in;
use crate::support::server_properties::fixtures::Account;
use crate::support::server_properties::library_fixtures::{
    list_rules, list_skills, rule_path, sample_rule, sample_skill, save_rule,
    save_skill, skill_path,
};
use crate::support::server_properties::outsider_access_properties::{
    Neighbours, start_neighbours,
};
use crate::support::server_properties::test_client::TestServer;
use crate::support::server_properties::workflow_fixtures::{
    create_workflow, release_workflow, workflow_agent,
};

pub const OWN: usize = 0;
pub const OTHER: usize = 1;
pub const OTHER_NAME: &str = "other";
const PLACES: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct ScopePick {
    workspaces: Option<[bool; PLACES]>,
    projects: Option<[bool; PLACES]>,
    names_missing_workspace: bool,
    names_missing_project: bool,
}

#[derive(Debug)]
pub struct Places {
    pub workspace_ids: [WorkspaceId; PLACES],
    pub project_ids: [ProjectId; PLACES],
}

#[derive(Debug)]
pub struct Library {
    pub skill: Skill,
    pub rule: Rule,
    pub workflow: Workflow,
}

#[derive(Debug, PartialEq)]
pub struct LibraryIds {
    pub skills: Vec<SkillId>,
    pub rules: Vec<RuleId>,
    pub workflows: Vec<WorkflowId>,
}

pub fn any_scope_pick() -> impl Strategy<Value = ScopePick> {
    (
        option::of(any::<[bool; PLACES]>()),
        option::of(any::<[bool; PLACES]>()),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(workspaces, projects, no_workspace, no_project)| {
            ScopePick {
                workspaces,
                projects,
                names_missing_workspace: no_workspace,
                names_missing_project: no_project,
            }
        })
}

pub fn any_placed_scope_pick() -> impl Strategy<Value = ScopePick> {
    any_scope_pick().prop_filter("is for a known place", |pick| {
        has_place(*pick, OWN) || has_place(*pick, OTHER)
    })
}

pub fn has_place(pick: ScopePick, place: usize) -> bool {
    pick.workspaces.is_none_or(|named| named[place])
        && pick.projects.is_none_or(|named| named[place])
}

pub fn is_only_for_own(pick: ScopePick) -> bool {
    has_place(pick, OWN) && !has_place(pick, OTHER)
}

pub fn without_projects(pick: ScopePick) -> ScopePick {
    ScopePick {
        projects: None,
        ..pick
    }
}

fn keep_named<Id: Copy>(
    ids: [Id; PLACES],
    is_named: [bool; PLACES],
) -> Vec<Id> {
    let pairs = ids.into_iter().zip(is_named);
    pairs
        .filter(|(_, named)| *named)
        .map(|(id, _)| id)
        .collect()
}

pub fn build_scope(pick: ScopePick, places: &Places) -> Scope {
    let workspaces = match pick.workspaces {
        None => WorkspaceScope::AllWorkspaces,
        Some(is_named) => {
            let mut workspaces = keep_named(places.workspace_ids, is_named);
            if pick.names_missing_workspace {
                workspaces.push(WorkspaceId(Uuid::new_v4()));
            }
            WorkspaceScope::OnlyWorkspaces { workspaces }
        }
    };
    let projects = match pick.projects {
        None => ProjectScope::AllProjects,
        Some(is_named) => {
            let mut projects = keep_named(places.project_ids, is_named);
            if pick.names_missing_project {
                projects.push(ProjectId(Uuid::new_v4()));
            }
            ProjectScope::OnlyProjects { projects }
        }
    };
    Scope {
        workspaces,
        projects,
    }
}

pub async fn open_places(test: &TestServer) -> (Neighbours, Places) {
    let neighbours = start_neighbours(test, OTHER_NAME).await;
    let owner = &neighbours.owner;
    let workspace_ids = [owner.workspace_id, neighbours.other_workspace_id];
    let own = save_project_in(test, owner, workspace_ids[OWN]).await;
    let other = save_project_in(test, owner, workspace_ids[OTHER]).await;
    let places = Places {
        workspace_ids,
        project_ids: [own.id, other.id],
    };
    (neighbours, places)
}

pub fn sample_library() -> Library {
    let agent = |name| workflow_agent(name, RunnerTarget::AnyFreeRunner);
    Library {
        skill: sample_skill("ios-release"),
        rule: sample_rule("Never push to main", true),
        workflow: release_workflow(agent("build"), agent("ship")),
    }
}

pub fn aim_library(library: &Library, scope: &Scope) -> Library {
    Library {
        skill: Skill {
            scope: scope.clone(),
            ..library.skill.clone()
        },
        rule: Rule {
            scope: scope.clone(),
            ..library.rule.clone()
        },
        workflow: Workflow {
            availability: scope.workspaces.clone(),
            ..library.workflow.clone()
        },
    }
}

pub async fn save_library(
    test: &TestServer,
    account: &Account,
    scope: &Scope,
) -> Library {
    let library = aim_library(&sample_library(), scope);
    save_skill(test, account, &library.skill).await;
    save_rule(test, account, &library.rule).await;
    create_workflow(test, account, library.workflow.clone()).await;
    library
}

pub async fn list_library(test: &TestServer, account: &Account) -> LibraryIds {
    let skills = list_skills(test, account).await;
    let rules = list_rules(test, account).await;
    let workflows: Vec<WorkflowListing> =
        test.get(&account.owner, WORKFLOWS).await.json();
    let mut ids = LibraryIds {
        skills: skills.iter().map(|skill| skill.id).collect(),
        rules: rules.iter().map(|rule| rule.id).collect(),
        workflows: workflows.iter().map(|saved| saved.workflow.id).collect(),
    };
    ids.skills.sort();
    ids.rules.sort();
    ids.workflows.sort();
    ids
}

pub fn expect_ids(
    saved: &[(ScopePick, Library)],
    member_of: &[usize],
) -> LibraryIds {
    let mut ids = LibraryIds {
        skills: Vec::new(),
        rules: Vec::new(),
        workflows: Vec::new(),
    };
    for (pick, library) in saved {
        if member_of.iter().any(|place| has_place(*pick, *place)) {
            ids.skills.push(library.skill.id);
            ids.rules.push(library.rule.id);
        }
        let named = pick.workspaces;
        if member_of
            .iter()
            .any(|place| named.is_none_or(|is_named| is_named[*place]))
        {
            ids.workflows.push(library.workflow.id);
        }
    }
    ids.skills.sort();
    ids.rules.sort();
    ids.workflows.sort();
    ids
}

pub async fn change_library(
    test: &TestServer,
    account: &Account,
    library: &Library,
) -> Vec<StatusCode> {
    let device = &account.owner;
    let everywhere = aim_library(library, &Scope::everywhere());
    let skill = SaveSkillRequest {
        skill: everywhere.skill,
    };
    let rule = SaveRuleRequest {
        rule: everywhere.rule,
    };
    let workflow = SaveWorkflowRequest {
        workflow: everywhere.workflow,
    };
    let signature = SignWorkflowRequest {
        signature: sign_workflow(device, &library.workflow, Utc::now())
            .expect("signs"),
    };
    let switch = SetRuleEnabledRequest {
        enabled: false,
        proof: None,
    };
    let skill_at = skill_path(library.skill.id);
    let rule_at = rule_path(library.rule.id);
    let workflow_at = format!("{WORKFLOWS}/{}", library.workflow.id.0);
    let undo_at = format!("{skill_at}/undo");
    let enabled_at = format!("{rule_at}/enabled");
    let signature_at = format!("{workflow_at}/signature");
    let discard_at = format!("{workflow_at}/discard");
    vec![
        test.post(device, SKILLS, &skill).await.status,
        test.put(device, &skill_at, &skill).await.status,
        test.post_empty(device, &undo_at).await.status,
        test.delete(device, &skill_at).await.status,
        test.post(device, RULES, &rule).await.status,
        test.put(device, &rule_at, &rule).await.status,
        test.put(device, &enabled_at, &switch).await.status,
        test.delete(device, &rule_at).await.status,
        test.put(device, &workflow_at, &workflow).await.status,
        test.post(device, &signature_at, &signature).await.status,
        test.post_empty(device, &discard_at).await.status,
        test.delete(device, &workflow_at).await.status,
    ]
}
