mod rule_properties;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

const SOURCE_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const BASE_MODULES: [&str; 5] = ["api", "core", "p2p", "security", "shared"];
const TOP_MODULES: [&str; 6] =
    ["ffi", "hub", "node", "runner", "server", "ui"];
const UNREAD_FOLDERS: [&str; 5] =
    ["build", "ephemeral", "target", "test", "tests"];

fn find_broken_rule(path: &str, text: &str) -> Option<String> {
    let parts: Vec<&str> =
        path.split('/').filter(|part| *part != "lib").collect();
    let module = parts.first()?;
    let place = parts.get(1).copied().unwrap_or_default();
    let feature = parts
        .get(2)
        .filter(|_| place == "features")
        .map(|name| name.split('.').next().unwrap_or(name));

    text.lines()
        .map(str::trim)
        .find(|line| {
            (path.ends_with("Cargo.toml") && lowers_a_base(module, line))
                || (place == "shared" && names_a_feature(line))
                || (path.ends_with(".dart") && enters_a_feature(line, feature))
                || (path.ends_with(".rs")
                    && place == "features"
                    && parts.len() == 3
                    && line.starts_with("pub mod "))
        })
        .map(|line| format!("{path}: {line}"))
}

fn lowers_a_base(module: &str, line: &str) -> bool {
    BASE_MODULES.contains(&module)
        && TOP_MODULES
            .iter()
            .any(|top| line.contains(&format!("path = \"../{top}\"")))
}

fn names_a_feature(line: &str) -> bool {
    line.contains("features::") || line.contains("/features/")
}

fn enters_a_feature(line: &str, own_feature: Option<&str>) -> bool {
    line.split_once("/features/")
        .and_then(|(_, rest)| rest.split_once('/'))
        .is_some_and(|(entered, _)| own_feature != Some(entered))
}

fn list_source_files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            if !UNREAD_FOLDERS.contains(&&*name) && !name.starts_with('.') {
                files.extend(list_source_files(&path)?);
            }
        } else if name == "Cargo.toml"
            || name.ends_with(".rs")
            || name.ends_with(".dart")
        {
            files.push(path);
        }
    }
    Ok(files)
}

#[test]
fn test_folder_rules_every_module_keeps_them() -> Result<(), Box<dyn Error>> {
    let source_folder = Path::new(SOURCE_FOLDER);
    let files = list_source_files(source_folder)?;
    assert_ne!(files.len(), 0);

    let mut broken = Vec::new();
    for file in files {
        let path = file.strip_prefix(source_folder)?.to_string_lossy();
        broken.extend(find_broken_rule(&path, &fs::read_to_string(&file)?));
    }

    assert_eq!(broken, Vec::<String>::new());
    Ok(())
}
