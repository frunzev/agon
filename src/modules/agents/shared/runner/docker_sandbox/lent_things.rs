use serde::Deserialize;
use serde_json::{Value, json};

const GLOBAL_SCOPE: &str = "global";
const NETWORK_RESOURCE: &str = "network";
const FILES_READ: &str = "filesystem:read";
const FILES_WRITTEN: &str = "filesystem:write";
const MACHINE_SCOPE_START: &str = "sandbox:";
const ALLOWED: &str = "allow";
const DENIED: &str = "deny";
const ANYWHERE: &str = "**";

#[derive(Deserialize)]
struct EngineSetting {
    key: String,
    #[serde(default)]
    value: Value,
}

#[derive(Deserialize)]
struct EngineRules {
    rules: Vec<EngineRule>,
}

#[derive(Deserialize)]
struct EngineRule {
    scope: String,
    resource_type: String,
    decision: String,
    #[serde(default)]
    resources: Vec<String>,
}

#[must_use]
pub fn list_strict_settings() -> Vec<(&'static str, Value)> {
    vec![
        ("telemetry.disabled", json!(true)),
        ("diagnostics.autoUpload", json!("no")),
        ("skills.defaultMode", json!("off")),
        ("ssh.agentForwardingEnabled", json!(false)),
        ("browser.enabled", json!(false)),
        ("model.server.enabled", json!(false)),
        ("clipboard.imagePaste", json!(false)),
        ("clipboard.textCopy", json!(false)),
        ("clipboard.textPaste", json!(false)),
        ("claude.chrome", json!(false)),
        ("claude.remoteControl", json!(false)),
        ("mcp.forceLocalGateway", json!(true)),
        ("mounts.allowSensitiveState", json!(false)),
    ]
}

#[must_use]
pub fn lends_nothing(printed_settings: &str) -> bool {
    let Ok(settings) =
        serde_json::from_str::<Vec<EngineSetting>>(printed_settings)
    else {
        return false;
    };
    list_strict_settings()
        .into_iter()
        .all(|(key, strict_value)| {
            settings.iter().any(|setting| {
                setting.key == key && setting.value == strict_value
            })
        })
}

#[must_use]
pub fn keeps_network_closed(printed_rules: &str) -> bool {
    let Ok(engine_rules) = serde_json::from_str::<EngineRules>(printed_rules)
    else {
        return false;
    };
    let mut global_rules = engine_rules.rules;
    global_rules.retain(|rule| {
        rule.scope == GLOBAL_SCOPE && rule.resource_type == NETWORK_RESOURCE
    });
    let is_anything_open =
        global_rules.iter().any(|rule| rule.decision == ALLOWED);
    let is_all_else_closed = global_rules.iter().any(|rule| {
        rule.decision == DENIED
            && rule.resources.iter().any(|site| site == ANYWHERE)
    });
    !is_anything_open && is_all_else_closed
}

#[must_use]
pub fn has_opened(
    printed_rules: &str,
    machine: &str,
    sites: &[String],
) -> bool {
    let Ok(engine_rules) = serde_json::from_str::<EngineRules>(printed_rules)
    else {
        return false;
    };
    let machine_scope = format!("{MACHINE_SCOPE_START}{machine}");
    sites.iter().all(|site| {
        engine_rules.rules.iter().any(|rule| {
            rule.scope == machine_scope
                && rule.resource_type == NETWORK_RESOURCE
                && rule.decision == ALLOWED
                && rule.resources.contains(site)
        })
    })
}

#[must_use]
pub fn opens_only(
    printed_rules: &str,
    machine: &str,
    sites: &[String],
) -> bool {
    let Ok(engine_rules) = serde_json::from_str::<EngineRules>(printed_rules)
    else {
        return false;
    };
    let machine_scope = format!("{MACHINE_SCOPE_START}{machine}");
    engine_rules
        .rules
        .iter()
        .filter(|rule| rule.resource_type != FILES_READ)
        .filter(|rule| rule.resource_type != FILES_WRITTEN)
        .filter(|rule| rule.decision != DENIED)
        .all(|rule| {
            rule.scope == machine_scope
                && rule.resource_type == NETWORK_RESOURCE
                && rule.resources.iter().all(|site| sites.contains(site))
        })
}
