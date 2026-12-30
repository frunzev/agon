use axum::Router;
use axum::routing::{get, post, put};

use super::skill_deletion::delete_skill;
use super::skill_improvements::{improve_skill, undo_skill_change};
use super::skills::{list_skills, save_skill, update_skill};
use crate::agents::features::edit_skills::{
    SKILL, SKILL_IMPROVEMENTS, SKILL_UNDO, SKILLS,
};
use crate::devices::SharedServer;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(SKILLS, get(list_skills).post(save_skill))
        .route(SKILL, put(update_skill).delete(delete_skill))
        .route(SKILL_IMPROVEMENTS, post(improve_skill))
        .route(SKILL_UNDO, post(undo_skill_change))
}
