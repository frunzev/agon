use agon_modules::agents::{
    Rule, SaveRuleRequest, SaveSkillRequest, SetRuleEnabledRequest, Skill,
    SkillImprovement, SkillSource, SkillUsage,
};
use agon_shared::ids::{RuleId, SkillId};
use agon_shared::scope::Scope;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::support::server_properties::fixtures::{
    Account, SEALED_DETAILS, create_account,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer,
};

pub const MOST_ITEMS: usize = 5;
pub const CHANGED_DETAILS: &str = "sealed-v1:Y2hhbmdlZA";
pub const DELETED_THEN_MISSING: [StatusCode; 2] =
    [StatusCode::NO_CONTENT, StatusCode::NOT_FOUND];

pub fn sample_skill(name: &str) -> Skill {
    Skill {
        id: SkillId(Uuid::new_v4()),
        name: name.to_owned(),
        summary: "Ship the iOS app".to_owned(),
        instructions: SEALED_DETAILS.to_owned(),
        scope: Scope::everywhere(),
        usage: SkillUsage::Automatic,
        source: SkillSource::Created,
        improvement: SkillImprovement::Never,
        history: Vec::new(),
        instructions_proof: None,
        proof: None,
    }
}

pub fn sample_rule(title: &str, enabled: bool) -> Rule {
    Rule {
        id: RuleId(Uuid::new_v4()),
        title: title.to_owned(),
        details: SEALED_DETAILS.to_owned(),
        scope: Scope::everywhere(),
        enabled,
        added_at: chrono::DateTime::UNIX_EPOCH,
        proof: None,
    }
}

pub fn skill_path(skill_id: SkillId) -> String {
    format!("/skills/{}", skill_id.0)
}

pub fn rule_path(rule_id: RuleId) -> String {
    format!("/rules/{}", rule_id.0)
}

pub async fn save_skill(test: &TestServer, account: &Account, skill: &Skill) {
    let request = SaveSkillRequest {
        skill: skill.clone(),
    };
    let response = test.post(&account.owner, "/skills", &request).await;
    assert_eq!(response.status, StatusCode::OK);
}

pub async fn save_rule(test: &TestServer, account: &Account, rule: &Rule) {
    let request = SaveRuleRequest { rule: rule.clone() };
    let response = test.post(&account.owner, "/rules", &request).await;
    assert_eq!(response.status, StatusCode::OK);
}

pub async fn switch_rule_off(
    test: &TestServer,
    account: &Account,
    rule_id: RuleId,
) -> StatusCode {
    let path = format!("{}/enabled", rule_path(rule_id));
    let request = SetRuleEnabledRequest {
        enabled: false,
        proof: None,
    };
    test.put(&account.owner, &path, &request).await.status
}

pub async fn list_skills(test: &TestServer, account: &Account) -> Vec<Skill> {
    test.get(&account.owner, "/skills").await.json()
}

pub async fn list_rules(test: &TestServer, account: &Account) -> Vec<Rule> {
    test.get(&account.owner, "/rules").await.json()
}

pub async fn save_then_update_skill(
    test: &TestServer,
    original: &Skill,
    changed: Skill,
) -> (StatusCode, Vec<Skill>) {
    let account = create_account(test).await;
    save_skill(test, &account, original).await;
    let request = SaveSkillRequest { skill: changed };
    let path = skill_path(original.id);
    let response = test.put(&account.owner, &path, &request).await;
    (response.status, list_skills(test, &account).await)
}

pub async fn save_then_update_rule(
    test: &TestServer,
    original: &Rule,
    changed: Rule,
) -> (TestResponse, Vec<Rule>) {
    let account = create_account(test).await;
    save_rule(test, &account, original).await;
    let request = SaveRuleRequest { rule: changed };
    let path = rule_path(original.id);
    let response = test.put(&account.owner, &path, &request).await;
    (response, list_rules(test, &account).await)
}

pub async fn delete_twice(
    test: &TestServer,
    account: &Account,
    path: &str,
) -> [StatusCode; 2] {
    let first = test.delete(&account.owner, path).await;
    let repeated = test.delete(&account.owner, path).await;
    [first.status, repeated.status]
}
