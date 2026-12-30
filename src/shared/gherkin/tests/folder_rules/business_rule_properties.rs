use proptest::prelude::{Strategy, prop_assert, prop_assert_eq, proptest};
use proptest::sample::select;

use crate::broken_rules::find_broken_rule;
use crate::layout::MODULES;

const NAME: &str = "[a-z]{1,8}_[a-z]{1,8}";
const TECHNICAL_IMPORTS: [&str; 17] = [
    "use axum::Json;",
    "use http::StatusCode;",
    "use hyper::Request;",
    "use reqwest::Method;",
    "use serde::Serialize;",
    "use serde_json::Value;",
    "use tokio::sync::Mutex;",
    "use std::fs;",
    "use std::io::Read;",
    "use std::{fs, mem};",
    "use std::net::IpAddr;",
    "use agon_shared::answering::ServerError;",
    "use agon_shared::files::replace_file;",
    "use agon_shared::git::GitCommand;",
    "use agon_shared::processes::run_program;",
    "use agon_shared::wire::ChangeTopic;",
    "use agon_shared::{ids::TaskId, wire::ChangeTopic};",
];
const BUSINESS_IMPORTS: [&str; 5] = [
    "use std::collections::BTreeMap;",
    "use agon_shared::ids::TaskId;",
    "use agon_shared::names::validate_name;",
    "use crate::shared::Workspace;",
    "use super::api::Decision;",
];

fn feature_folder() -> impl Strategy<Value = String> {
    (select(MODULES.to_vec()), NAME)
        .prop_map(|(module, name)| format!("modules/{module}/features/{name}"))
}

proptest! {
    #[test]
    fn test_find_broken_rule_property_rules_name_no_web_file_or_saved_data(
        folder in feature_folder(),
        part in NAME,
        technical in select(TECHNICAL_IMPORTS.to_vec()),
        business in select(BUSINESS_IMPORTS.to_vec()),
    ) {
        let rules = [
            format!("{folder}/rules.rs"),
            format!("{folder}/rules/{part}.rs"),
        ];

        for file in &rules {
            let text = format!("{business}\n{technical}");
            let broken = format!("{file}: {technical}");
            prop_assert_eq!(find_broken_rule(file, &text), Some(broken));
            prop_assert_eq!(find_broken_rule(file, business), None);
        }
    }

    #[test]
    fn test_find_broken_rule_property_other_parts_use_web_and_files(
        folder in feature_folder(),
        file in select(vec!["api", "server", "device", "server/rules"]),
        technical in select(TECHNICAL_IMPORTS.to_vec()),
    ) {
        let path = format!("{folder}/{file}.rs");

        prop_assert!(find_broken_rule(&path, technical).is_none());
    }
}
