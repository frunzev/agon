use orchestration_core::identifiers::{RuleId, SkillId};
use uuid::Uuid;

pub(super) fn log_left_out_skill(skill_id: SkillId) {
    log_left_out_item("skill", skill_id.0);
}

pub(super) fn log_left_out_rule(rule_id: RuleId) {
    log_left_out_item("rule", rule_id.0);
}

fn log_left_out_item(kind: &str, identifier: Uuid) {
    eprintln!(
        "{kind} {identifier} is left out of the list: its sealed text \
         cannot be opened with any workspace key"
    );
}
