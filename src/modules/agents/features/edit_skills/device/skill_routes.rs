use agon_shared::ids::SkillId;
use reqwest::Method;

use crate::agents::features::edit_skills::{
    ImproveSkillRequest, SKILL, SKILL_IMPROVEMENTS, SKILL_UNDO, SKILLS,
    SaveSkillRequest, Skill,
};
use crate::devices::{
    NodeError, SignedServerClient, decode_answer, fill_identifier_route,
};

const SKILL_PLACEHOLDER: &str = "skill_id";

impl SignedServerClient<'_> {
    pub async fn list_skills(&self) -> Result<Vec<Skill>, NodeError> {
        self.fetch(SKILLS).await
    }

    pub async fn save_skill(
        &self,
        request: &SaveSkillRequest,
    ) -> Result<(), NodeError> {
        self.submit(Method::POST, SKILLS, request).await
    }

    pub async fn update_skill(
        &self,
        skill_id: SkillId,
        request: &SaveSkillRequest,
    ) -> Result<Skill, NodeError> {
        let path = fill_skill_route(SKILL, skill_id);
        self.exchange(Method::PUT, &path, request).await
    }

    pub async fn improve_skill(
        &self,
        skill_id: SkillId,
        request: &ImproveSkillRequest,
    ) -> Result<(), NodeError> {
        let path = fill_skill_route(SKILL_IMPROVEMENTS, skill_id);
        self.submit(Method::POST, &path, request).await
    }

    pub async fn undo_skill_change(
        &self,
        skill_id: SkillId,
    ) -> Result<Skill, NodeError> {
        let path = fill_skill_route(SKILL_UNDO, skill_id);
        let answer = self.submit_without_body(Method::POST, &path).await?;
        decode_answer(&answer)
    }

    pub async fn delete_skill(
        &self,
        skill_id: SkillId,
    ) -> Result<(), NodeError> {
        let path = fill_skill_route(SKILL, skill_id);
        self.submit_without_body(Method::DELETE, &path).await?;
        Ok(())
    }
}

fn fill_skill_route(template: &str, skill_id: SkillId) -> String {
    fill_identifier_route(template, SKILL_PLACEHOLDER, skill_id.0)
}
