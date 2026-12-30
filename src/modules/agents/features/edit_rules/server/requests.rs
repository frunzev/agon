use axum::Router;
use axum::routing::{get, put};

use super::rules::{
    delete_rule, list_rules, save_rule, set_rule_enabled, update_rule,
};
use crate::agents::features::edit_rules::{RULE, RULE_ENABLED, RULES};
use crate::devices::SharedServer;

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(RULES, get(list_rules).post(save_rule))
        .route(RULE, put(update_rule).delete(delete_rule))
        .route(RULE_ENABLED, put(set_rule_enabled))
}
