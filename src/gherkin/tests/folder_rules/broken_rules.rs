use crate::layout::{MODULES, PARTS_BEFORE_THE_SPLIT};

const RUST_LIST: &str = "mod.rs";
const RUST_API: &str = "api.rs";
const DART_API: &str = "api.dart";
const TECHNICAL_NAMES: [&str; 10] = [
    "axum",
    "http::",
    "serde",
    "tokio",
    "std::fs",
    "std::net",
    "std::{",
    "agon_shared::answering",
    "agon_shared::wire",
    "agon_shared::{",
];

pub fn find_broken_rule(path: &str, text: &str) -> Option<String> {
    let parts: Vec<&str> =
        path.split('/').filter(|part| *part != "lib").collect();
    if is_loose_file(&parts) {
        return Some(format!("{path}: outside of a feature"));
    }
    text.lines()
        .map(str::trim)
        .find(|line| is_forbidden(&parts, line))
        .map(|line| format!("{path}: {line}"))
}

fn is_loose_file(parts: &[&str]) -> bool {
    matches!(parts, ["modules", _, "features", file] if *file != RUST_LIST)
}

fn is_forbidden(parts: &[&str], line: &str) -> bool {
    match parts {
        ["ui", "shared", ..] => names_a_feature(line),
        ["ui", inner @ ..] => enters_a_feature_past_its_api(inner, line),
        ["start", ..] => enters_a_module_past_its_api(line),
        ["shared", ..] => {
            imports_from_above(line) || needs_an_unsplit_part(line)
        }
        ["modules", _, inner @ ..] => {
            names_the_start(line)
                || enters_a_module_past_its_api(line)
                || needs_an_unsplit_part(line)
                || breaks_a_module_rule(inner, line)
        }
        ["gherkin", ..] => imports_from_above(line),
        _ => names_the_start(line) || enters_a_module_past_its_api(line),
    }
}

fn breaks_a_module_rule(inner: &[&str], line: &str) -> bool {
    let is_api = inner.last() == Some(&RUST_API);
    let is_rules = matches!(inner, ["features", _, "rules.rs" | "rules", ..]);
    let is_module_shared = inner.first() == Some(&"shared");

    (is_api && line.starts_with("pub mod "))
        || (is_rules && names_technology(line))
        || (is_module_shared && names_a_feature(line))
        || names_another_feature(inner, line)
}

fn imports_from_above(line: &str) -> bool {
    names_a_module(line) || names_the_start(line)
}

fn names_a_module(line: &str) -> bool {
    let is_own_name = line.starts_with("name = ");
    MODULES.iter().any(|module| {
        line.contains(&format!("agon_{module}::"))
            || line.contains(&format!("use agon_{module} "))
            || line.contains(&format!("/modules/{module}"))
            || (!is_own_name && names_package(line, module))
    })
}

fn names_package(line: &str, module: &str) -> bool {
    let package = format!("agon-{module}");
    line.split(|letter: char| !letter.is_alphanumeric() && letter != '-')
        .any(|word| word == package)
}

fn names_the_start(line: &str) -> bool {
    ["agon_start", "agon-start", "../start/"]
        .iter()
        .any(|name| line.contains(name))
}

fn enters_a_module_past_its_api(line: &str) -> bool {
    MODULES.iter().any(|module| {
        let is_inner_import = line
            .split(&format!("agon_{module}::"))
            .skip(1)
            .map(|named| named.trim_start_matches('{'))
            .any(|named| {
                named.starts_with("features::")
                    || named.starts_with("shared::")
            });
        is_inner_import
            || [&format!("/modules/{module}/"), &format!("../{module}/")]
                .iter()
                .any(|folder| line.contains(folder.as_str()))
    })
}

fn names_technology(line: &str) -> bool {
    TECHNICAL_NAMES.iter().any(|name| line.contains(name))
}

fn needs_an_unsplit_part(line: &str) -> bool {
    PARTS_BEFORE_THE_SPLIT
        .iter()
        .any(|part| line.starts_with(&format!("orchestration-{part} ")))
}

fn names_a_feature(line: &str) -> bool {
    line.contains("features::") || line.contains("/features/")
}

fn names_another_feature(inner: &[&str], line: &str) -> bool {
    let ["features", own, file @ ..] = inner else {
        return false;
    };
    let climbs_out = line.contains("super::super::")
        || (file == [RUST_API] && line.contains("super::"));
    let names_other = line.split("features::").skip(1).any(|named| {
        named
            .strip_prefix(own)
            .is_none_or(|rest| !rest.starts_with("::"))
    });
    climbs_out || names_other
}

fn enters_a_feature_past_its_api(inner: &[&str], line: &str) -> bool {
    let Some((_, entered)) = line.split_once("/features/") else {
        return false;
    };
    let entered: Vec<&str> = entered
        .split(['\'', '"'])
        .next()
        .unwrap_or_default()
        .split('/')
        .collect();
    let own = if inner.first() == Some(&"features") {
        &inner[1..]
    } else {
        &[]
    };
    match entered[..] {
        [_, DART_API] => false,
        [area, feature, file] => {
            own.first() != Some(&area)
                || (feature != "shared"
                    && file != DART_API
                    && own.get(1) != Some(&feature))
        }
        _ => true,
    }
}
