use std::collections::{BTreeMap, BTreeSet};

use crate::broken_rules::find_entered_file;

const APP: &str = "app";
const SHARED: &str = "shared";

pub fn find_lonely_shared_files(files: &[(String, String)]) -> Vec<String> {
    let users = list_users(files);
    let mut lonely = Vec::new();
    for (path, _) in files {
        let Some(scope) = find_shared_scope(path) else {
            continue;
        };
        let zones = find_zones(path, scope, &users);
        if zones.len() < 2 {
            let zones: Vec<&str> = zones.into_iter().collect();
            lonely.push(format!("{path}: only for {zones:?}"));
        }
    }
    lonely
}

fn list_users(files: &[(String, String)]) -> BTreeMap<String, Vec<&str>> {
    let mut users: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for (path, text) in files {
        let parts: Vec<&str> = path.split('/').collect();
        for line in text.lines() {
            if let Some(used) = find_entered_file(&parts, line) {
                users.entry(used.join("/")).or_default().push(path);
            }
        }
    }
    users
}

fn find_shared_scope(path: &str) -> Option<&str> {
    let parts: Vec<&str> = path.split('/').collect();
    match parts[..] {
        [SHARED, ..] => Some(""),
        ["features", module, SHARED, ..] => Some(module),
        _ => None,
    }
}

fn find_zones<'a>(
    path: &str,
    scope: &str,
    users: &BTreeMap<String, Vec<&'a str>>,
) -> BTreeSet<&'a str> {
    let mut zones = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut left = users.get(path).cloned().unwrap_or_default();
    while let Some(user) = left.pop() {
        if !seen.insert(user) {
            continue;
        }
        if find_shared_scope(user) == Some(scope) {
            left.extend(users.get(user).into_iter().flatten());
        } else {
            zones.extend(find_zone(user, scope));
        }
    }
    zones
}

fn find_zone<'a>(user: &'a str, scope: &str) -> Option<&'a str> {
    let parts: Vec<&str> = user.split('/').collect();
    match parts[..] {
        ["features", module, ..] if scope.is_empty() => Some(module),
        ["features", module, feature, _] if module == scope => Some(feature),
        [_] if scope.is_empty() => Some(APP),
        _ => None,
    }
}
