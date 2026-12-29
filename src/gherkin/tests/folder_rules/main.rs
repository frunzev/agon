mod broken_rules;
mod business_rule_properties;
mod layout;
mod layout_properties;
mod rule_properties;
mod start_properties;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use broken_rules::find_broken_rule;
use layout::{
    find_wrong_entries, find_wrong_feature_entries, find_wrong_modules,
    find_wrong_places,
};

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

fn find_wrong_names(
    folder: &Path,
    find_wrong: impl Fn(&[&str]) -> Vec<String>,
) -> std::io::Result<Vec<String>> {
    let names = list_names(folder)?;
    let entries: Vec<&str> = names.iter().map(String::as_str).collect();
    let place = folder.strip_prefix(SOURCE_FOLDER).unwrap_or(folder);
    Ok(find_wrong(&entries)
        .into_iter()
        .map(|wrong| format!("{}: {wrong}", place.display()))
        .collect())
}

fn list_folders(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let names = list_names(folder)?;
    let entries = names.iter().map(|name| folder.join(name));
    Ok(entries.filter(|entry| entry.is_dir()).collect())
}

#[test]
fn test_folder_layout_every_place_holds_only_its_parts()
-> Result<(), Box<dyn Error>> {
    let source_folder = Path::new(SOURCE_FOLDER);
    let modules_folder = source_folder.join("modules");
    let mut wrong = find_wrong_names(source_folder, find_wrong_places)?;
    wrong.extend(find_wrong_names(&modules_folder, find_wrong_modules)?);
    for module in list_folders(&modules_folder)? {
        wrong.extend(find_wrong_names(&module, find_wrong_entries)?);
        for feature in list_folders(&module.join("features"))? {
            let name = feature.file_name().unwrap_or_default();
            let name = name.to_string_lossy();
            wrong.extend(find_wrong_names(&feature, |entries| {
                find_wrong_feature_entries(&name, entries)
            })?);
        }
    }

    assert_eq!(wrong, Vec::<String>::new());
    Ok(())
}
