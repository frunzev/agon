mod broken_rules;
mod business_rule_properties;
mod layout;
mod layout_properties;
mod rule_properties;
mod screen_properties;
mod shared_files;
mod start_properties;

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use broken_rules::find_broken_rule;
use layout::{
    MODULES, SCREENS, find_wrong_entries, find_wrong_feature_entries,
    find_wrong_modules, find_wrong_places, find_wrong_screen_areas,
    find_wrong_screen_features, find_wrong_screen_files,
    find_wrong_shared_entries, find_wrong_start_folders,
    find_wrong_start_parts, is_extra_test_folder,
};
use shared_files::find_lonely_shared_files;

const SOURCE_FOLDER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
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
            || name.ends_with(".md")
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

fn read_folder_name(folder: &Path) -> String {
    let name = folder.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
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
    let mut modules = list_folders(&modules_folder)?;
    modules
        .retain(|module| MODULES.contains(&read_folder_name(module).as_str()));
    for module in modules {
        wrong.extend(find_wrong_names(&module, find_wrong_entries)?);
        for feature in list_folders(&module.join("features"))? {
            let name = read_folder_name(&feature);
            wrong.extend(find_wrong_names(&feature, |entries| {
                find_wrong_feature_entries(&name, entries)
            })?);
        }
    }

    assert_eq!(wrong, Vec::<String>::new());
    Ok(())
}

fn list_all_folders(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut folders = Vec::new();
    for inner in list_folders(folder)? {
        if !UNREAD_FOLDERS.contains(&read_folder_name(&inner).as_str()) {
            folders.extend(list_all_folders(&inner)?);
        }
        folders.push(inner);
    }
    Ok(folders)
}

#[test]
fn test_folder_layout_tests_lie_only_beside_a_module_or_a_feature()
-> Result<(), Box<dyn Error>> {
    let source_folder = Path::new(SOURCE_FOLDER);
    let mut extra = Vec::new();
    for module in MODULES {
        let module_folder = source_folder.join("modules").join(module);
        for folder in list_all_folders(&module_folder)? {
            let place = folder.strip_prefix(source_folder)?.to_string_lossy();
            if is_extra_test_folder(&place) {
                extra.push(place.into_owned());
            }
        }
    }

    assert_eq!(extra, Vec::<String>::new());
    Ok(())
}

#[test]
fn test_folder_layout_the_start_and_the_shared_folder_hold_only_their_parts()
-> Result<(), Box<dyn Error>> {
    let source_folder = Path::new(SOURCE_FOLDER);
    let shared_folder = source_folder.join("shared");
    let start_folder = source_folder.join("start");
    let mut wrong =
        find_wrong_names(&shared_folder, find_wrong_shared_entries)?;
    wrong.extend(find_wrong_names(&start_folder, find_wrong_start_parts)?);
    for part in list_folders(&start_folder)? {
        let folders: Vec<String> = list_folders(&part)?
            .iter()
            .map(|folder| read_folder_name(folder))
            .collect();
        let folders: Vec<&str> = folders.iter().map(String::as_str).collect();
        let name = read_folder_name(&part);
        wrong.extend(
            find_wrong_start_folders(&name, &folders)
                .into_iter()
                .map(|folder| format!("start/{name}: {folder}")),
        );
    }

    assert_eq!(wrong, Vec::<String>::new());
    Ok(())
}

#[test]
fn test_folder_layout_the_screens_have_the_names_of_the_modules()
-> Result<(), Box<dyn Error>> {
    let modules_folder = Path::new(SOURCE_FOLDER).join("modules");
    let screens_folder = modules_folder.join(SCREENS).join("lib");
    let areas_folder = screens_folder.join("features");
    let mut wrong =
        find_wrong_names(&screens_folder, find_wrong_screen_files)?;
    wrong.extend(find_wrong_names(&areas_folder, find_wrong_screen_areas)?);
    for module in MODULES {
        let features =
            list_names(&modules_folder.join(module).join("features"))?;
        let features: Vec<&str> =
            features.iter().map(String::as_str).collect();
        wrong.extend(find_wrong_names(
            &areas_folder.join(module),
            |entries| find_wrong_screen_features(entries, &features),
        )?);
    }

    assert_eq!(wrong, Vec::<String>::new());
    Ok(())
}

#[test]
fn test_folder_layout_shared_screen_files_serve_at_least_two_places()
-> Result<(), Box<dyn Error>> {
    let screens_folder = Path::new(SOURCE_FOLDER)
        .join("modules")
        .join(SCREENS)
        .join("lib");
    let mut files = Vec::new();
    for file in list_source_files(&screens_folder)? {
        let path = file.strip_prefix(&screens_folder)?.to_string_lossy();
        files.push((path.into_owned(), fs::read_to_string(&file)?));
    }
    assert_ne!(files.len(), 0);

    assert_eq!(find_lonely_shared_files(&files), Vec::<String>::new());
    Ok(())
}
