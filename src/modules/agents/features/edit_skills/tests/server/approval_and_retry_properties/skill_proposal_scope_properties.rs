use agon_modules::agents::{ImproveSkillRequest, Skill, SkillImprovement};
use agon_modules::devices::DeviceRole;
use agon_modules::tasks::{
    ApprovalDecision, ApprovalRequest, RunnerTarget, TaskStart,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::RunId;
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::approval_and_retry_properties::skill_proposal_desk::{
    APPROVALS_PATH, asking_or_automatic,
};
use crate::support::server_properties::approval_decisions::decide_approval;
use crate::support::server_properties::deletion_fixtures::save_project_in;
use crate::support::server_properties::fixtures::{
    heartbeat_with, identity_from_seed, one_agent_task, pair_device,
    save_task, send_heartbeat,
};
use crate::support::server_properties::library_access_fixtures::{
    OWN, ScopePick, any_placed_scope_pick, build_scope, has_place,
    is_only_for_own, open_places,
};
use crate::support::server_properties::library_fixtures::{
    sample_skill, save_skill,
};
use crate::support::server_properties::outsider_access_properties::Neighbours;
use crate::support::server_properties::run_fixtures::claim_by;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::skill_improvement_fixtures::{
    PROPOSAL_SUMMARY, PROPOSED_INSTRUCTIONS, improvement_path,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const PROPOSAL_CASES: u32 = 12;
const RUNNER_SEED: u8 = 44;
const RUNNER_NAME: &str = "office-server";

struct ProposalDesk {
    neighbours: Neighbours,
    runner: DeviceIdentity,
    skill: Skill,
    run_id: RunId,
}

async fn open_proposal_desk(
    test: &TestServer,
    pick: ScopePick,
    improvement: SkillImprovement,
) -> ProposalDesk {
    let (neighbours, places) = open_places(test).await;
    let owner = &neighbours.owner;
    let runner = identity_from_seed(RUNNER_SEED);
    pair_device(test, owner, &runner, RUNNER_NAME, DeviceRole::Runner).await;
    send_heartbeat(test, &runner, &heartbeat_with(&[], 1, 0)).await;
    let skill = Skill {
        scope: build_scope(pick, &places),
        improvement,
        ..sample_skill("ios-release")
    };
    save_skill(test, owner, &skill).await;

    let own_project = places.project_ids[OWN];
    let task = one_agent_task(own_project, RunnerTarget::AnyFreeRunner, None);
    save_task(test, owner, task, TaskStart::Now).await;
    let claimed = claim_by(test, &runner).await;
    let run = claimed.expect("the runner gets the run");
    ProposalDesk {
        neighbours,
        runner,
        skill,
        run_id: run.id,
    }
}

async fn open_desk_for_sister_skill(
    test: &TestServer,
    pick: ScopePick,
    improvement: SkillImprovement,
) -> ProposalDesk {
    let desk = open_proposal_desk(test, pick, improvement).await;
    let owner = &desk.neighbours.owner;
    let sister = save_project_in(test, owner, owner.workspace_id).await;
    let scope = Scope {
        workspaces: WorkspaceScope::AllWorkspaces,
        projects: ProjectScope::OnlyProjects {
            projects: vec![sister.id],
        },
    };
    let skill = Skill {
        scope,
        improvement: desk.skill.improvement,
        ..sample_skill("android-release")
    };
    save_skill(test, owner, &skill).await;
    ProposalDesk { skill, ..desk }
}

async fn propose_change(test: &TestServer, desk: &ProposalDesk) -> StatusCode {
    let request = ImproveSkillRequest {
        run_id: desk.run_id,
        summary: PROPOSAL_SUMMARY.to_owned(),
        instructions: PROPOSED_INSTRUCTIONS.to_owned(),
        proof: None,
    };
    let path = improvement_path(&desk.skill);
    test.post(&desk.runner, &path, &request).await.status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPOSAL_CASES))]

    #[test]
    fn test_take_improvement_property_a_run_improves_only_its_own_skills(
        pick in any_placed_scope_pick(),
        improvement in asking_or_automatic(),
    ) {
        let test = TestServer::start();
        let (status, before) = block_on(async {
            let desk = open_proposal_desk(&test, pick, improvement).await;
            let before = read_state(&test);
            (propose_change(&test, &desk).await, before)
        });

        if has_place(pick, OWN) {
            prop_assert_eq!(status, StatusCode::NO_CONTENT);
        } else {
            prop_assert_eq!(status, StatusCode::FORBIDDEN);
            prop_assert_eq!(read_state(&test), before);
        }
    }

    #[test]
    fn test_require_run_skill_property_a_sister_projects_skill_stays(
        pick in any_placed_scope_pick(),
        improvement in asking_or_automatic(),
    ) {
        let test = TestServer::start();
        let (status, before) = block_on(async {
            let desk =
                open_desk_for_sister_skill(&test, pick, improvement).await;
            let before = read_state(&test);
            (propose_change(&test, &desk).await, before)
        });

        prop_assert_eq!(status, StatusCode::FORBIDDEN);
        prop_assert_eq!(read_state(&test), before);
    }

    #[test]
    fn test_take_improvement_property_only_a_runner_of_all_places_saves_it(
        pick in any_placed_scope_pick()
            .prop_filter("covers the run", |pick| has_place(*pick, OWN)),
    ) {
        let test = TestServer::start();
        let (status, skill_id, approvals) = block_on(async {
            let automatic = SkillImprovement::Auto;
            let desk = open_proposal_desk(&test, pick, automatic).await;
            let status = propose_change(&test, &desk).await;
            let owner = &desk.neighbours.owner.owner;
            let approvals: Vec<ApprovalRequest> =
                test.get(owner, APPROVALS_PATH).await.json();
            (status, desk.skill.id, approvals)
        });

        prop_assert_eq!(status, StatusCode::NO_CONTENT);
        let saved_skill = &read_state(&test).skills[&skill_id];
        let is_saved = saved_skill.instructions == PROPOSED_INSTRUCTIONS;
        prop_assert_eq!(is_saved, is_only_for_own(pick));
        prop_assert_eq!(approvals.is_empty(), is_only_for_own(pick));
    }

    #[test]
    fn test_require_approval_access_property_a_skill_needs_all_its_places(
        pick in any_placed_scope_pick()
            .prop_filter("covers the run", |pick| has_place(*pick, OWN)),
    ) {
        let test = TestServer::start();
        let (guest_count, by_guest, by_owner) = block_on(async {
            let asking = SkillImprovement::AskMe;
            let desk = open_proposal_desk(&test, pick, asking).await;
            propose_change(&test, &desk).await;
            let guest = &desk.neighbours.outsider.owner;
            let owner = &desk.neighbours.owner.owner;
            let shown_to_guest: Vec<ApprovalRequest> =
                test.get(guest, APPROVALS_PATH).await.json();
            let shown_to_owner: Vec<ApprovalRequest> =
                test.get(owner, APPROVALS_PATH).await.json();
            let proposal = &shown_to_owner[0];
            let denied = ApprovalDecision::Denied;
            let by_guest =
                decide_approval(&test, guest, proposal, denied).await;
            let approved = ApprovalDecision::Approved;
            let by_owner =
                decide_approval(&test, owner, proposal, approved).await;
            (shown_to_guest.len(), by_guest, by_owner)
        });

        if is_only_for_own(pick) {
            prop_assert_eq!((guest_count, by_guest), (1, StatusCode::OK));
            prop_assert_eq!(by_owner, StatusCode::CONFLICT);
        } else {
            let hidden = (0, StatusCode::FORBIDDEN);
            prop_assert_eq!((guest_count, by_guest), hidden);
            prop_assert_eq!(by_owner, StatusCode::OK);
        }
    }
}
