mod broken_rules;
mod layout;
mod layout_properties;
mod rule_properties;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use broken_rules::find_broken_rule;
use layout::{MODULES, PARTS_BEFORE_THE_SPLIT, find_wrong_entries};

const SOURCE_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
const UNREAD_FOLDERS: [&str; 5] =
    ["build", "ephemeral", "target", "test", "tests"];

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

fn list_names(folder: &Path) -> std::io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') {
            names.push(name);
        }
    }
    Ok(names)
}

#[test]
fn test_folder_rules_modules_and_features_speak_only_through_an_api()
-> Result<(), Box<dyn Error>> {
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

#[test]
fn test_folder_layout_every_module_has_the_same_parts()
-> Result<(), Box<dyn Error>> {
    let source_folder = Path::new(SOURCE_FOLDER);
    let mut wrong = Vec::new();
    for name in list_names(source_folder)? {
        let folder = source_folder.join(&name);
        if MODULES.contains(&name.as_str()) {
            let names = list_names(&folder)?;
            let entries: Vec<&str> =
                names.iter().map(String::as_str).collect();
            wrong.extend(
                find_wrong_entries(&entries)
                    .into_iter()
                    .map(|entry| format!("{name}: {entry}")),
            );
        } else if name != "shared"
            && !PARTS_BEFORE_THE_SPLIT.contains(&name.as_str())
        {
            wrong.push(name);
        }
    }

    assert_eq!(wrong, Vec::<String>::new());
    Ok(())
}
