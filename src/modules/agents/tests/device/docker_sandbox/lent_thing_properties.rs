use agon_modules::agents::{
    keeps_network_closed, lends_nothing, list_sites, list_strict_settings,
    opens_only,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use serde_json::{Value, json};

const MACHINE: &str = "run.0.1";
const MACHINE_SCOPE: &str = "sandbox:run.0.1";
const ANYWHERE: &str = "**";
const GLOBAL_SCOPE: &str = "global";

fn describe_strict_settings() -> Vec<Value> {
    list_strict_settings()
        .into_iter()
        .map(|(key, value)| json!({ "key": key, "value": value }))
        .collect()
}

fn describe_rule(
    scope: &str,
    kind: &str,
    decision: &str,
    places: &[String],
) -> Value {
    json!({
        "scope": scope,
        "resource_type": kind,
        "decision": decision,
        "resources": places,
    })
}

fn print_rules(rules: &[Value]) -> String {
    json!({ "rules": rules }).to_string()
}

fn everywhere() -> Vec<String> {
    vec![ANYWHERE.to_owned()]
}

fn usual_rules() -> Vec<Value> {
    vec![
        describe_rule(GLOBAL_SCOPE, "filesystem:read", "allow", &everywhere()),
        describe_rule(GLOBAL_SCOPE, "network", "deny", &everywhere()),
    ]
}

fn any_hosts() -> impl Strategy<Value = Vec<String>> {
    vec("[a-z]{1,8}\\.com", 1..5)
}

proptest! {
    #[test]
    fn test_lends_nothing_property_one_loose_setting_is_enough_to_refuse(
        position in any::<Index>(),
        loose_value in prop_oneof![
            any::<bool>().prop_map(Value::from),
            "[a-z]{0,6}".prop_map(Value::from),
            Just(Value::Null),
        ],
        is_missing in any::<bool>(),
    ) {
        let strict_settings = describe_strict_settings();
        let position = position.index(strict_settings.len());
        prop_assume!(strict_settings[position]["value"] != loose_value);
        let printed = Value::from(strict_settings.clone()).to_string();
        prop_assert!(lends_nothing(&printed));

        let mut settings = strict_settings;
        if is_missing {
            settings.remove(position);
        } else {
            settings[position]["value"] = loose_value;
        }

        prop_assert!(!lends_nothing(&Value::from(settings).to_string()));
    }

    #[test]
    fn test_rule_checks_property_an_unreadable_answer_is_never_trusted(
        printed in any::<String>(),
    ) {
        prop_assert!(!lends_nothing(&printed));
        prop_assert!(!keeps_network_closed(&printed));
        prop_assert!(!opens_only(&printed, MACHINE, &[]));
    }

    #[test]
    fn test_keeps_network_closed_property_any_open_site_is_noticed(
        hosts in any_hosts(),
        position in any::<Index>(),
    ) {
        let mut rules = usual_rules();
        prop_assert!(keeps_network_closed(&print_rules(&rules)));
        let open_rule =
            describe_rule(GLOBAL_SCOPE, "network", "allow", &hosts);

        rules.insert(position.index(rules.len() + 1), open_rule);

        prop_assert!(!keeps_network_closed(&print_rules(&rules)));
    }

    #[test]
    fn test_keeps_network_closed_property_closing_some_sites_is_not_enough(
        hosts in any_hosts(),
    ) {
        let rule = describe_rule(GLOBAL_SCOPE, "network", "deny", &hosts);

        prop_assert!(!keeps_network_closed(&print_rules(&[rule])));
        prop_assert!(!keeps_network_closed(&print_rules(&[])));
    }

    #[test]
    fn test_opens_only_property_every_other_opening_is_noticed(
        hosts in any_hosts(),
        other_site in "[a-z]{1,8}\\.org:443",
        other_scope in "sandbox:[a-z]{1,8}",
        other_kind in "[a-z]{1,8}",
        change in 0..4_u8,
    ) {
        let sites = list_sites(&hosts);
        let mut rules = usual_rules();
        rules.push(describe_rule(MACHINE_SCOPE, "network", "allow", &sites));
        prop_assert!(opens_only(&print_rules(&rules), MACHINE, &sites));

        rules.push(match change {
            0 => describe_rule(
                MACHINE_SCOPE, "network", "allow", &[other_site],
            ),
            1 => describe_rule(&other_scope, "network", "allow", &sites),
            2 => describe_rule(MACHINE_SCOPE, &other_kind, "allow", &sites),
            _ => describe_rule(GLOBAL_SCOPE, "network", "allow", &sites),
        });

        prop_assert!(!opens_only(&print_rules(&rules), MACHINE, &sites));
    }
}
