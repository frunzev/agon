use agon_shared::ids::RuleId;
use reqwest::Method;

use crate::agents::features::edit_rules::{
    RULE, RULE_ENABLED, RULES, Rule, SaveRuleRequest, SetRuleEnabledRequest,
};
use crate::devices::{NodeError, SignedServerClient, fill_identifier_route};

const RULE_PLACEHOLDER: &str = "rule_id";

impl SignedServerClient<'_> {
    pub async fn list_rules(&self) -> Result<Vec<Rule>, NodeError> {
        self.fetch(RULES).await
    }

    pub async fn save_rule(
        &self,
        request: &SaveRuleRequest,
    ) -> Result<(), NodeError> {
        self.submit(Method::POST, RULES, request).await
    }

    pub async fn update_rule(
        &self,
        rule_id: RuleId,
        request: &SaveRuleRequest,
    ) -> Result<Rule, NodeError> {
        let path = fill_rule_route(RULE, rule_id);
        self.exchange(Method::PUT, &path, request).await
    }

    pub async fn delete_rule(&self, rule_id: RuleId) -> Result<(), NodeError> {
        let path = fill_rule_route(RULE, rule_id);
        self.submit_without_body(Method::DELETE, &path).await?;
        Ok(())
    }

    pub async fn set_rule_enabled(
        &self,
        rule_id: RuleId,
        request: &SetRuleEnabledRequest,
    ) -> Result<(), NodeError> {
        let path = fill_rule_route(RULE_ENABLED, rule_id);
        self.submit(Method::PUT, &path, request).await
    }
}

fn fill_rule_route(template: &str, rule_id: RuleId) -> String {
    fill_identifier_route(template, RULE_PLACEHOLDER, rule_id.0)
}
