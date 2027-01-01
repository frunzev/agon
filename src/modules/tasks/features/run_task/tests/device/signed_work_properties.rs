use agon_modules::agents::{
    AgentInstructions, Skill, SkillImprovement, SkillInstructions,
};
use agon_modules::devices::{DeviceFiles, DeviceRole};
use agon_modules::projects::Project;
use agon_modules::tasks::{RunAssignment, TaskDoer, check_signed_work};
use agon_modules::workflows::Workflow;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{SkillId, WorkspaceId};
use agon_shared::policies::ApprovalPolicy;
use chrono::TimeDelta;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use tempfile::TempDir;
use uuid::Uuid;

use super::signed_work_desk::{
    FalseSigner, PART_COUNT, describe_member, is_refused, list_false_signer,
    plain_work, prove, sign_all, sign_part,
};
use crate::support::entity_strategies::{sample_skill, sample_time};
use crate::support::property_failure::fail;

type Change = (&'static str, fn(&mut RunAssignment));
type Withdrawal = (&'static str, fn(&mut RunAssignment));

const CHANGES: [Change; 23] = [
    ("the title", |work| work.task.title.push('!')),
    ("the text", |work| work.task.details.push('!')),
    ("the doer", |work| {
        work.task.doer =
            TaskDoer::OneAgent(agon_modules::agents::AgentChoice::plain(
                agon_modules::agents::AgentKind::Codex,
            ));
    }),
    ("asking in the task", |work| {
        work.task.approval_policy = Some(ApprovalPolicy::NeverAsk);
    }),
    ("the skills of the task", |work| {
        work.task.skills.push(SkillId(Uuid::from_u128(9)));
    }),
    ("the place of the agent", |work| {
        work.task.agent_place = None;
    }),
    ("the project name", |work| {
        change_project(work, |project| project.name.push('!'));
    }),
    ("asking in the project", |work| {
        change_project(work, |project| {
            project.approval_policy = Some(ApprovalPolicy::NeverAsk);
        });
    }),
    ("the repositories", |work| {
        change_project(work, |project| project.repositories.clear());
    }),
    ("the step text", |work| {
        change_workflow(work, |workflow| {
            workflow.agents[0].task.push('!');
        });
    }),
    ("asking in the step", |work| {
        change_workflow(work, |workflow| {
            workflow.agents[0].approval_policy = None;
        });
    }),
    ("the sites of the step", |work| {
        change_workflow(work, |workflow| {
            let hosts = &mut workflow.agents[0].limits.allowed_hosts;
            hosts.push("evil.test".to_owned());
        });
    }),
    ("the workflow itself", |work| {
        change_workflow(work, |workflow| {
            workflow.id = agon_shared::ids::WorkflowId(Uuid::from_u128(77));
        });
    }),
    ("the rule title", |work| work.rules[0].title.push('!')),
    ("the rule text", |work| work.rules[0].details.push('!')),
    ("the rule switch", |work| {
        work.rules[0].enabled = !work.rules[0].enabled;
    }),
    ("the skill name", |work| work.skills[0].name.push('!')),
    ("the skill summary", |work| work.skills[0].summary.push('!')),
    ("the skill instructions", |work| {
        work.skills[0].instructions.push('!');
    }),
    ("who improves the skill", |work| {
        work.skills[0].improvement = SkillImprovement::Auto;
    }),
    ("asking in the workspace", |work| {
        work.workspace_approval_policy = ApprovalPolicy::NeverAsk;
    }),
    ("the hidden files", |work| {
        work.protected_files.patterns.clear();
    }),
    ("the workspace", |work| {
        work.workspace_id = WorkspaceId(Uuid::from_u128(78));
    }),
];

const WITHDRAWALS: [Withdrawal; 8] = [
    ("task", |work| work.task.proof = None),
    ("project", |work| {
        change_project(work, |project| project.proof = None);
    }),
    ("workflow", |work| {
        change_workflow(work, |workflow| {
            if let Some(signature) = &mut workflow.signature {
                signature.proof = None;
            }
        });
    }),
    ("rule", |work| work.rules[0].proof = None),
    ("skill", |work| work.skills[0].proof = None),
    ("instructions", |work| {
        work.skills[0].instructions_proof = None;
    }),
    ("asking", |work| {
        work.workspace_proofs.approval_policy = None;
    }),
    ("files", |work| work.workspace_proofs.protected_files = None),
];

fn change_project(
    work: &mut RunAssignment,
    change: impl FnOnce(&mut Project),
) {
    if let Some(project) = &mut work.project {
        change(project);
    }
}

fn change_workflow(
    work: &mut RunAssignment,
    change: impl FnOnce(&mut Workflow),
) {
    if let Some(workflow) = &mut work.workflow {
        change(workflow);
    }
}

proptest! {
    #[test]
    fn test_check_signed_work_property_only_what_a_client_signed_is_done(
        text in "[a-z ]{1,24}",
        role in prop_oneof![
            Just(DeviceRole::Client),
            Just(DeviceRole::ClientAndRunner),
        ],
        change in select(&CHANGES[..]),
        withdrawal in select(&WITHDRAWALS[..]),
    ) {
        let client = DeviceIdentity::generate().map_err(fail)?;
        let mut work = plain_work(&text)?;
        sign_all(&mut work, &client)?;
        let devices = [describe_member(&client, role, work.workspace_id)];

        let checked = check_signed_work(&work, &devices).map_err(fail)?;
        prop_assert_eq!(checked.len(), PART_COUNT);
        for signed in &checked {
            prop_assert_eq!(signed.signed_at, sample_time());
        }

        let mut changed = work.clone();
        change.1(&mut changed);
        prop_assert!(is_refused(&changed, &devices), "{}", change.0);

        let mut unsigned = work.clone();
        withdrawal.1(&mut unsigned);
        prop_assert!(is_refused(&unsigned, &devices), "{}", withdrawal.0);
    }

    #[test]
    fn test_admit_signed_work_property_every_part_may_change_on_its_own(
        text in "[a-z ]{1,24}",
        changed_parts in vec(0..PART_COUNT, 1..12),
    ) {
        let folder = TempDir::new().map_err(fail)?;
        let files = DeviceFiles::open(folder.path()).map_err(fail)?;
        let client = DeviceIdentity::generate().map_err(fail)?;
        let mut work = plain_work(&text)?;
        sign_all(&mut work, &client)?;
        let role = DeviceRole::Client;
        let devices = [describe_member(&client, role, work.workspace_id)];
        for part in changed_parts {
            sign_part(&mut work, part, &client)?;

            let checked = check_signed_work(&work, &devices).map_err(fail)?;
            let admitted = files.admit_signed_work(&checked);

            prop_assert!(admitted.is_ok(), "{part}: {admitted:?}");
        }
    }

    #[test]
    fn test_check_signed_work_property_no_other_device_can_sign(
        text in "[a-z ]{1,24}",
        false_signer in select(vec![
            FalseSigner::Runner,
            FalseSigner::Revoked,
            FalseSigner::OtherWorkspace,
            FalseSigner::Unlisted,
        ]),
        part in 0..PART_COUNT,
    ) {
        let client = DeviceIdentity::generate().map_err(fail)?;
        let other = DeviceIdentity::generate().map_err(fail)?;
        let mut work = plain_work(&text)?;
        let workspace_id = work.workspace_id;
        sign_all(&mut work, &client)?;
        sign_part(&mut work, part, &other)?;
        let mut devices =
            list_false_signer(false_signer, &other, workspace_id);
        devices.push(describe_member(
            &client,
            DeviceRole::Client,
            workspace_id,
        ));

        prop_assert!(is_refused(&work, &devices));
    }

    #[test]
    fn test_check_signed_work_property_agents_improve_only_what_they_may(
        text in "[a-z ]{1,24}",
        improvement in select(vec![
            SkillImprovement::Never,
            SkillImprovement::AskMe,
            SkillImprovement::Auto,
        ]),
        role in select(vec![
            DeviceRole::Client,
            DeviceRole::ClientAndRunner,
            DeviceRole::Runner,
        ]),
        signs_as_agent in any::<bool>(),
    ) {
        let client = DeviceIdentity::generate().map_err(fail)?;
        let signer = DeviceIdentity::generate().map_err(fail)?;
        let mut work = plain_work("Fix the login")?;
        work.skills[0].improvement = improvement;
        sign_all(&mut work, &client)?;
        work.skills[0].instructions = text;
        sign_part(&mut work, 5, &signer)?;
        if signs_as_agent {
            let skill = &mut work.skills[0];
            let words = SkillInstructions::from(&*skill);
            skill.instructions_proof =
                prove(&signer, &AgentInstructions(&words))?;
        }
        let workspace_id = work.workspace_id;
        let devices = [
            describe_member(&client, DeviceRole::Client, workspace_id),
            describe_member(&signer, role, workspace_id),
        ];

        let checked = check_signed_work(&work, &devices);

        let is_followed = if signs_as_agent {
            improvement == SkillImprovement::Auto
        } else {
            role != DeviceRole::Runner
        };
        prop_assert_eq!(checked.is_ok(), is_followed);
    }

    #[test]
    fn test_check_signed_work_property_a_signature_fits_one_item_only(
        texts in ("[a-z]{1,9}", "[A-Z]{1,9}"),
        later in 1..1_000_i64,
    ) {
        let client = DeviceIdentity::generate().map_err(fail)?;
        let mut work = plain_work(&texts.0)?;
        sign_all(&mut work, &client)?;
        let devices = [describe_member(
            &client,
            DeviceRole::Client,
            work.workspace_id,
        )];

        let mut other_skill = Skill {
            id: SkillId(Uuid::from_u128(44)),
            ..sample_skill(&texts.1)
        };
        other_skill.instructions_proof =
            prove(&client, &SkillInstructions::from(&other_skill))?;
        let mut swapped = work.clone();
        swapped.skills[0].instructions = other_skill.instructions;
        swapped.skills[0].instructions_proof = other_skill.instructions_proof;
        prop_assert!(is_refused(&swapped, &devices));

        let mut redated = work.clone();
        if let Some(proof) = &mut redated.task.proof {
            proof.signed_at += TimeDelta::milliseconds(later);
        }
        prop_assert!(is_refused(&redated, &devices));
    }
}
