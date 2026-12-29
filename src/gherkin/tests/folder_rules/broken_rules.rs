use crate::layout::{MODULES, PARTS_BEFORE_THE_SPLIT};

const RUST_LIST: &str = "mod.rs";
const RUST_API: &str = "api.rs";
const DART_API: &str = "api.dart";

pub fn find_broken_rule(path: &str, text: &str) -> Option<String> {
    let parts: Vec<&str> =
        path.split('/').filter(|part| *part != "lib").collect();
    let module = *parts.first()?;
    if is_loose_file(module, &parts) {
        return Some(format!("{path}: outside of a feature"));
    }
    text.lines()
        .map(str::trim)
        .find(|line| is_forbidden(module, &parts, line))
        .map(|line| format!("{path}: {line}"))
}

fn is_loose_file(module: &str, parts: &[&str]) -> bool {
    let is_split = MODULES.contains(&module);
    is_split && matches!(parts, [_, "features", file] if *file != RUST_LIST)
}

fn is_forbidden(module: &str, parts: &[&str], line: &str) -> bool {
    let is_shared_by_all = module == "shared";
    let is_module = MODULES.contains(&module);
    let is_module_shared = parts.get(1) == Some(&"shared");
    let is_api = parts.last() == Some(&RUST_API);

    ((is_shared_by_all || is_module) && names_a_module(line))
        || ((is_shared_by_all || is_module) && needs_an_unsplit_part(line))
        || (is_module && is_api && line.starts_with("pub mod "))
        || (is_module_shared && names_a_feature(line))
        || (is_module && names_another_feature(parts, line))
        || enters_a_feature_past_its_api(module, parts, line)
}

fn names_a_module(line: &str) -> bool {
    MODULES.iter().any(|module| {
        line.contains(&format!("agon_{module}::"))
            || line.contains(&format!("agon-{module} "))
    })
}

fn needs_an_unsplit_part(line: &str) -> bool {
    PARTS_BEFORE_THE_SPLIT
        .iter()
        .any(|part| line.starts_with(&format!("orchestration-{part} ")))
}

fn names_a_feature(line: &str) -> bool {
    line.contains("features::") || line.contains("/features/")
}

fn names_another_feature(parts: &[&str], line: &str) -> bool {
    let [_, "features", own, inner @ ..] = parts else {
        return false;
    };
    let climbs_out = line.contains("super::super::")
        || (inner == [RUST_API] && line.contains("super::"));
    let names_other = line.split("features::").skip(1).any(|named| {
        named
            .strip_prefix(own)
            .is_none_or(|rest| !rest.starts_with("::"))
    });
    climbs_out || names_other
}

fn enters_a_feature_past_its_api(
    module: &str,
    parts: &[&str],
    line: &str,
) -> bool {
    if module != "ui" {
        return false;
    }
    let Some((_, entered)) = line.split_once("/features/") else {
        return false;
    };
    let entered: Vec<&str> = entered
        .split(['\'', '"'])
        .next()
        .unwrap_or_default()
        .split('/')
        .collect();
    let own = if parts.get(1) == Some(&"features") {
        &parts[2..]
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
