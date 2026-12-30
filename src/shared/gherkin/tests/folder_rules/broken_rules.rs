use std::path::Path;

use crate::layout::{MAIN_WINDOW, MODULES, SCREENS};

const RUST_LIST: &str = "mod.rs";
const RUST_API: &str = "api.rs";
const DART_API: &str = "api.dart";
const DART_IMPORTS: [&str; 3] = ["import ", "export ", "part "];
const DART_PACKAGE: &str = "package:agent_orchestration/";
const APP_FILES: [&str; 2] = ["app.dart", "main.dart"];
const SCREEN_CODE: &str = "modules/ui/lib/";
const INNER_FOLDERS: [&str; 2] = ["features", "shared"];
const START_PACKAGES: [&str; 3] = ["ffi", "node", "server"];
const OLD_PACKAGES: [&str; 6] =
    ["api", "core", "hub", "p2p", "runner", "security"];
const TECHNICAL_NAMES: [&str; 16] = [
    "axum",
    "http::",
    "hyper::",
    "reqwest",
    "serde",
    "tokio",
    "std::fs",
    "std::io",
    "std::net",
    "std::{",
    "agon_shared::answering",
    "agon_shared::files",
    "agon_shared::git",
    "agon_shared::processes",
    "agon_shared::wire",
    "agon_shared::{",
];

pub fn find_broken_rule(path: &str, text: &str) -> Option<String> {
    let parts: Vec<&str> =
        path.split('/').filter(|part| *part != "lib").collect();
    if is_guide(path) {
        return Some(format!("{path}: a guide beside the code"));
    }
    if is_loose_file(&parts) {
        return Some(format!("{path}: outside of a feature"));
    }
    if lies_in_a_deeper_module(&parts) {
        return Some(format!("{path}: a module inside of a module"));
    }
    text.lines()
        .map(str::trim)
        .find(|line| is_forbidden(&parts, line))
        .map(|line| format!("{path}: {line}"))
}

fn is_guide(path: &str) -> bool {
    let is_platform_file =
        path.starts_with("modules/ui/") && !path.starts_with(SCREEN_CODE);
    let kind = Path::new(path).extension();
    kind.is_some_and(|kind| kind.eq_ignore_ascii_case("md"))
        && !is_platform_file
}

fn is_loose_file(parts: &[&str]) -> bool {
    matches!(parts, ["modules", _, "features", file] if *file != RUST_LIST)
}

fn lies_in_a_deeper_module(parts: &[&str]) -> bool {
    let inner = match parts {
        ["modules", SCREENS, ..] | ["modules", _, "features", _, RUST_API] => {
            return false;
        }
        ["modules", _, "features", _, inner @ ..]
        | ["modules", _, "shared", inner @ ..] => inner,
        _ => return false,
    };
    inner
        .iter()
        .any(|part| *part == RUST_API || INNER_FOLDERS.contains(part))
}

fn is_forbidden(parts: &[&str], line: &str) -> bool {
    match parts {
        ["modules", SCREENS, inner @ ..] => {
            (inner.first() == Some(&"shared") && names_a_feature(line))
                || breaks_a_screen_rule(inner, line)
        }
        ["modules", "lib.rs"] => !lists_a_module(line),
        ["modules", _, "features", RUST_LIST] => !lists_a_feature(line),
        ["modules", module, inner @ ..] => {
            names_the_start(line)
                || names_a_package(line, &OLD_PACKAGES)
                || leaves_the_modules(line)
                || passes_an_api(Some(module), line)
                || breaks_a_module_rule(inner, line)
        }
        ["shared", ..] => {
            names_a_module(line)
                || names_the_start(line)
                || names_a_package(line, &OLD_PACKAGES)
        }
        ["start", ..] => {
            names_a_package(line, &OLD_PACKAGES) || passes_an_api(None, line)
        }
        _ => false,
    }
}

fn breaks_a_module_rule(inner: &[&str], line: &str) -> bool {
    let is_api = inner.last() == Some(&RUST_API);
    let is_rules = matches!(inner, ["features", _, "rules.rs" | "rules", ..]);
    let is_module_shared = inner.first() == Some(&"shared");

    (is_api && line.starts_with("pub") && line.contains(" mod "))
        || (is_rules && names_technology(line))
        || (is_module_shared && names_a_feature(line))
        || names_another_feature(inner, line)
}

fn lists_a_module(line: &str) -> bool {
    line.is_empty()
        || MODULES.iter().any(|module| {
            line == format!("#[path = \"{module}/api.rs\"]")
                || line == format!("pub mod {module};")
        })
}

fn lists_a_feature(line: &str) -> bool {
    line.is_empty()
        || (line.starts_with("#[path = \"") && line.ends_with("/api.rs\"]"))
        || (line.starts_with("pub mod ") && line.ends_with(';'))
}

fn names_a_module(line: &str) -> bool {
    ["agon_modules", "agon-modules", "../modules"]
        .iter()
        .any(|name| line.contains(name))
}

fn names_the_start(line: &str) -> bool {
    names_a_package(line, &START_PACKAGES)
        || ["agon_start", "agon-start", "../start/"]
            .iter()
            .any(|name| line.contains(name))
}

fn names_a_package(line: &str, packages: &[&str]) -> bool {
    packages.iter().any(|package| {
        line.starts_with(&format!("orchestration-{package} "))
            || line.starts_with(&format!("orchestration-{package}."))
            || line.contains(&format!("\"orchestration-{package}\""))
            || line.contains(&format!("orchestration_{package}::"))
    })
}

fn leaves_the_modules(line: &str) -> bool {
    line.split_once("path = \"../").is_some_and(|(_, target)| {
        !target.starts_with("shared\"") && !target.starts_with("shared/")
    })
}

fn passes_an_api(own: Option<&str>, line: &str) -> bool {
    let opens_a_file = line.contains("path = ") && !line.contains("/tests/");
    MODULES.iter().any(|module| {
        let names_inside = INNER_FOLDERS
            .iter()
            .any(|inner| line.contains(&format!("{module}::{inner}")));
        (names_inside && own != Some(*module))
            || (opens_a_file && line.contains(&format!("/{module}/")))
    })
}

fn names_technology(line: &str) -> bool {
    TECHNICAL_NAMES.iter().any(|name| line.contains(name))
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

fn breaks_a_screen_rule(inner: &[&str], line: &str) -> bool {
    let Some(entered) = find_entered_file(inner, line) else {
        return false;
    };
    match entered[..] {
        [file] => APP_FILES.contains(&file) && !may_open_the_app(inner),
        ["features", ref entered @ ..] => {
            enters_a_feature_past_its_api(inner, entered)
        }
        _ => false,
    }
}

fn may_open_the_app(inner: &[&str]) -> bool {
    matches!(inner, [_] | ["features", MAIN_WINDOW, ..])
}

pub fn find_entered_file<'path>(
    inner: &[&'path str],
    line: &'path str,
) -> Option<Vec<&'path str>> {
    if !DART_IMPORTS.iter().any(|word| line.starts_with(word)) {
        return None;
    }
    let address = line.split(['\'', '"']).nth(1)?;
    if let Some(file) = address.strip_prefix(DART_PACKAGE) {
        return Some(file.split('/').collect());
    }
    if address.contains(':') {
        return None;
    }
    let (_, folder) = inner.split_last()?;
    let mut entered = folder.to_vec();
    for step in address.split('/') {
        match step {
            "." => {}
            ".." => {
                entered.pop();
            }
            _ => entered.push(step),
        }
    }
    Some(entered)
}

fn enters_a_feature_past_its_api(inner: &[&str], entered: &[&str]) -> bool {
    let own = inner.strip_prefix(&["features"]).unwrap_or_default();
    match entered {
        [_, DART_API] => false,
        [area, _, _] if own == [*area, DART_API] => false,
        [area, feature, file] => {
            own.first() != Some(area)
                || (*feature != "shared"
                    && *file != DART_API
                    && own.get(1) != Some(feature))
        }
        _ => true,
    }
}
