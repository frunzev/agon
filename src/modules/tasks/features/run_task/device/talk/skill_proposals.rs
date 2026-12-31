use super::agent_transcript::AgentTranscript;
use crate::agents::{
    ImproveSkillRequest, Skill, describe_instruction_change,
    parse_skill_improvements,
};
use crate::projects::BranchPusher;
use crate::tasks::features::run_task::{
    RunContext, RunnerServer, log_skill_proposal_failure,
};

pub async fn hand_over_skill_improvements<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    skills: &[&Skill],
    transcript: &AgentTranscript,
) {
    let Some(final_message) = &transcript.final_message else {
        return;
    };
    for proposal in parse_skill_improvements(final_message, skills) {
        let skill = proposal.skill;
        let summary = describe_instruction_change(
            &skill.instructions,
            &proposal.instructions,
        );
        let request = ImproveSkillRequest {
            run_id: context.run_id,
            summary,
            instructions: proposal.instructions,
            proof: skill.instructions_proof.clone(),
        };

        let handed_over = context
            .server
            .propose_skill_improvement(skill.id, &request)
            .await;
        if let Err(problem) = handed_over {
            log_skill_proposal_failure(context.run_id, skill.id, &problem);
        }
    }
}
